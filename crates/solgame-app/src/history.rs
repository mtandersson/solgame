//! Native, local completed attempts. A future importer should use a separate
//! store: imported observations do not have a native attempt identity.
use crate::{
    files::{self as fs, File, OpenOptions},
    platform::{self, Instant},
    spec_game::SpecGame,
};
use solgame_core::scoring::Natural;
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAX_RECORD_BYTES: u64 = 256;
pub(crate) const MAX_DIRECTORY_ENTRIES: usize = 10_000;
pub const RECENT_LIMIT: usize = 8;
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct AttemptId {
    nanos: u128,
    process: u32,
    serial: u64,
}

impl AttemptId {
    #[allow(clippy::new_without_default)] // Every id differs, so none is a default.
    pub fn new() -> Self {
        Self {
            nanos: platform::wall_clock()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            process: platform::process_id(),
            serial: SEQUENCE.fetch_add(1, Ordering::Relaxed),
        }
    }

    pub(crate) fn parse_key(key: &str) -> Option<Self> {
        let mut parts = key.split('-');
        let id = Self {
            nanos: u128::from_str_radix(parts.next()?, 16).ok()?,
            process: u32::from_str_radix(parts.next()?, 16).ok()?,
            serial: u64::from_str_radix(parts.next()?, 16).ok()?,
        };
        (id.key() == key).then_some(id)
    }

    /// Opaque identity bytes for the generic save format.
    pub fn to_bytes(self) -> Vec<u8> {
        let mut out = self.nanos.to_le_bytes().to_vec();
        out.extend(self.process.to_le_bytes());
        out.extend(self.serial.to_le_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 28 {
            return None;
        }
        Some(Self {
            nanos: u128::from_le_bytes(bytes[..16].try_into().ok()?),
            process: u32::from_le_bytes(bytes[16..20].try_into().ok()?),
            serial: u64::from_le_bytes(bytes[20..].try_into().ok()?),
        })
    }

    /// When the attempt began: the identity is minted at deal start, so this is
    /// stable metadata for wins, losses and abandoned deals alike.
    pub fn started(self) -> SystemTime {
        let nanos = u64::try_from(self.nanos).unwrap_or(u64::MAX);
        UNIX_EPOCH + Duration::from_nanos(nanos)
    }

    pub(crate) fn key(self) -> String {
        format!(
            "{:032x}-{:08x}-{:016x}",
            self.nanos, self.process, self.serial
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Variant {
    /// A game played through the shared engine, keyed by its registry id.
    Spec(SpecGame),
}

static ALL: std::sync::LazyLock<Vec<Variant>> =
    std::sync::LazyLock::new(|| SpecGame::all().iter().copied().map(Variant::Spec).collect());

impl Variant {
    pub const KLONDIKE_DRAW_ONE: Self = Self::Spec(SpecGame::built_in(
        solgame_core::engine::klondike::KLONDIKE_DRAW1,
    ));
    pub const KLONDIKE_DRAW_THREE: Self = Self::Spec(SpecGame::built_in(
        solgame_core::engine::klondike::KLONDIKE_DRAW3,
    ));

    /// History identity of a shared-engine game, by its registry id. Vegas
    /// deals count as the Klondike of the same draw.
    pub fn from_game_id(id: &str) -> Option<Self> {
        use solgame_core::engine::klondike::{VEGAS_DRAW1, VEGAS_DRAW3};
        Some(match id {
            VEGAS_DRAW1 => Self::KLONDIKE_DRAW_ONE,
            VEGAS_DRAW3 => Self::KLONDIKE_DRAW_THREE,
            _ => return SpecGame::from_id(id).map(Self::Spec),
        })
    }

    /// Every history identity, in registry order.
    pub fn all() -> &'static [Self] {
        &ALL
    }

    pub fn title(self) -> &'static str {
        let Self::Spec(game) = self;
        game.title()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WinStats {
    pub wins: usize,
    pub quickest_ms: Option<u64>,
    pub fewest_moves: Option<u64>,
    pub last_win: Option<SystemTime>,
    /// Deals replaced after at least one move without being won.
    pub abandoned: usize,
    pub lost: usize,
    /// Consecutive wins ending at the newest recorded deal; abandoning resets it.
    pub current_streak: usize,
    pub best_streak: usize,
    /// Best Standard or natural score for this exact game variant, never the
    /// total row. Only wins count, except where a natural score also ranks
    /// unfinished deals.
    pub best_score: Option<RecordedScore>,
}

impl WinStats {
    pub fn percent(self) -> String {
        if self.played() == 0 {
            return "—".into();
        }
        format!("{:.1}%", self.wins as f64 * 100. / self.played() as f64)
    }
    pub fn played(self) -> usize {
        self.wins + self.abandoned + self.lost
    }
}

#[derive(Debug, Default)]
pub struct Summary {
    by_game: HashMap<Variant, WinStats>,
    pub total: WinStats,
    /// The wins that had the warning about lost deals on (#1041).
    pub warned_wins: usize,
}

/// One deal in the history.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub deal: Win,
    pub outcome: Outcome,
    /// Whether the warning about lost deals was on.
    pub warned: bool,
    /// When it ended, as far as the file tells.
    pub recorded: Option<SystemTime>,
}

impl Summary {
    /// `log` has the oldest deal first, so that streaks follow play order.
    pub fn of<'a>(log: impl IntoIterator<Item = &'a Entry>) -> Self {
        let mut summary = Self::default();
        for entry in log {
            if entry.outcome == Outcome::Helped {
                continue;
            }
            let won = entry.outcome == Outcome::Won;
            let date = entry.recorded.filter(|_| won);
            summary.count(entry.deal, won, entry.outcome == Outcome::Lost, date);
            summary.warned_wins += usize::from(won && entry.warned);
        }
        summary
    }

    pub fn for_variant(&self, variant: Variant) -> WinStats {
        self.by_game.get(&variant).copied().unwrap_or_default()
    }

    /// The best score of every built-in game added up, and how many games that
    /// is. Vegas money and the player's own rules are never part of it.
    pub fn overall(&self) -> (i64, usize) {
        Variant::all()
            .iter()
            .filter_map(|game| self.for_variant(*game).best_score)
            .fold((0, 0), |(sum, games), best| {
                (sum + best.overall(), games + 1)
            })
    }

    /// Record outcomes oldest first so streaks follow play order.
    fn count(&mut self, record: Win, won: bool, lost: bool, date: Option<SystemTime>) {
        let win = won.then_some(record);
        let game = self.by_game.entry(record.deal.variant).or_default();
        if let Some(score) = record.score.filter(|score| score.ranks(won)) {
            if game.best_score.is_none_or(|best| score.beats(best)) {
                game.best_score = Some(score);
            }
        }
        for row in [game, &mut self.total] {
            if let Some(win) = win {
                row.wins += 1;
                row.fewest_moves = Some(row.fewest_moves.map_or(win.moves, |n| n.min(win.moves)));
                row.last_win = row.last_win.max(date);
                row.current_streak += 1;
                row.best_streak = row.best_streak.max(row.current_streak);
                row.quickest_ms = Some(
                    row.quickest_ms
                        .map_or(win.elapsed_ms, |best| best.min(win.elapsed_ms)),
                );
            } else {
                if lost {
                    row.lost += 1;
                } else {
                    row.abandoned += 1;
                }
                row.current_streak = 0;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Deal {
    pub variant: Variant,
    pub shuffle_version: u8,
    pub seed: u64,
}

/// Optional locally recorded score. A tag keeps unlike scoring modes distinct.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordedScore {
    Standard(i64),
    Vegas(i64),
    /// The game's own score, such as cards left in Golf.
    Natural(Natural, i64),
}

impl RecordedScore {
    pub const fn points(self) -> i64 {
        match self {
            Self::Standard(points) | Self::Vegas(points) | Self::Natural(_, points) => points,
        }
    }

    pub const fn mode(self) -> solgame_core::scoring::Mode {
        match self {
            Self::Standard(_) => solgame_core::scoring::Mode::Standard,
            Self::Vegas(_) => solgame_core::scoring::Mode::Vegas,
            Self::Natural(..) => solgame_core::scoring::Mode::None,
        }
    }

    /// Whether a deal that ended this way may hold the game's best score.
    pub const fn ranks(self, won: bool) -> bool {
        match self {
            Self::Standard(_) => won,
            Self::Vegas(_) => false,
            Self::Natural(kind, _) => won || kind.ranks_unfinished(),
        }
    }

    fn beats(self, other: Self) -> bool {
        match self {
            Self::Natural(kind, points) if kind.lower_is_better() => points < other.points(),
            _ => self.points() > other.points(),
        }
    }

    /// What this adds to the overall score as the best score of its game.
    pub fn overall(self) -> i64 {
        match self {
            Self::Standard(points) => points,
            Self::Vegas(_) => 0,
            Self::Natural(kind, points) => kind.overall(points),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Standard(points) => format!("Standard {points}"),
            Self::Vegas(points) => format!("Vegas {points}"),
            Self::Natural(Natural::Golf, points) => format!("Cards left {points}"),
            Self::Natural(_, points) => format!("Score {points}"),
        }
    }
}

/// How a recorded attempt ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Won,
    Lost,
    Abandoned,
    /// The hidden cards were shown (#898), so it counts in no statistics.
    Helped,
}

impl Outcome {
    pub const ALL: [Outcome; 4] = [
        Outcome::Won,
        Outcome::Lost,
        Outcome::Abandoned,
        Outcome::Helped,
    ];
    /// The ways that have a folder of records. A helped deal is in one of them too.
    const RECORDED: [Outcome; 3] = [Outcome::Won, Outcome::Lost, Outcome::Abandoned];

    pub const fn label(self) -> &'static str {
        match self {
            Outcome::Won => "Won",
            Outcome::Lost => "Lost",
            Outcome::Abandoned => "Abandoned",
            Outcome::Helped => "Helped",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Win {
    pub attempt: AttemptId,
    pub deal: Deal,
    pub elapsed_ms: u64,
    pub moves: u64,
    pub score: Option<RecordedScore>,
}

/// Own one per new/replayed deal; retain it across undo. First win is canonical.
pub struct Attempt {
    id: AttemptId,
    deal: Deal,
    running_since: Option<Instant>,
    elapsed_before: Duration,
    first_win: Option<Win>,
}

impl Attempt {
    pub fn start(deal: Deal) -> Self {
        Self {
            id: AttemptId::new(),
            deal,
            running_since: None,
            elapsed_before: Duration::ZERO,
            first_win: None,
        }
    }

    pub fn resume_unwon(id: AttemptId, deal: Deal, elapsed_ms: u64) -> Self {
        Self {
            id,
            deal,
            running_since: Some(Instant::now()),
            elapsed_before: Duration::from_millis(elapsed_ms),
            first_win: None,
        }
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed_at(Instant::now())
            .as_millis()
            .min(u128::from(u64::MAX)) as u64
    }

    fn elapsed_at(&self, now: Instant) -> Duration {
        self.elapsed_before
            .saturating_add(self.running_since.map_or(Duration::ZERO, |started| {
                now.saturating_duration_since(started)
            }))
    }

    /// Pauses exclude background and modal time. Each transition is
    /// idempotent and preserves the same attempt and the existing save format.
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.set_clock_paused_at(paused, Instant::now());
    }

    fn set_clock_paused_at(&mut self, paused: bool, now: Instant) {
        if paused || self.first_win.is_some() {
            self.elapsed_before = self.elapsed_at(now);
            self.running_since = None;
        } else if self.running_since.is_none() {
            self.running_since = Some(now);
        }
    }

    /// An unfinished attempt's record, for the abandoned category.
    pub fn progress(&self, moves: u64) -> Win {
        Win {
            attempt: self.id,
            deal: self.deal,
            elapsed_ms: self.elapsed_ms(),
            moves,
            score: None,
        }
    }

    pub fn has_won(&self) -> bool {
        self.first_win.is_some()
    }

    pub fn deal(&self) -> Deal {
        self.deal
    }

    pub fn id(&self) -> AttemptId {
        self.id
    }

    /// Call on a confirmed engine win. A later re-win (or retry after an I/O
    /// error) returns the identical first record, not another completed game.
    pub fn won(&mut self, moves: u64) -> Win {
        self.won_with_score(moves, |_| None)
    }

    pub(crate) fn won_with_score(
        &mut self,
        moves: u64,
        score_at: impl FnOnce(u64) -> Option<RecordedScore>,
    ) -> Win {
        if let Some(win) = self.first_win {
            return win;
        }
        self.set_clock_paused(true);
        let mut win = self.progress(moves);
        win.score = score_at(win.elapsed_ms);
        self.first_win = Some(win);
        win
    }
}

/// The deals whose hidden cards have been shown, and when.
#[derive(Default)]
pub struct Helped(Vec<(Win, Option<SystemTime>)>);

impl Helped {
    /// Whether help was used in this attempt, or in another one at the same
    /// deal before this one `ended`. `None` is now.
    pub fn covers(&self, record: &Win, ended: Option<SystemTime>) -> bool {
        self.0.iter().any(|(helped, shown)| {
            helped.attempt == record.attempt
                || helped.deal == record.deal && ended.is_none_or(|ended| *shown <= Some(ended))
        })
    }
}

fn changed(path: &std::path::Path) -> Option<SystemTime> {
    fs::symlink_metadata(path).ok()?.modified().ok()
}

/// A history directory with one immutable record per native attempt.
pub struct History {
    dir: PathBuf,
}

impl History {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn for_user() -> io::Result<Self> {
        fs::data_dir()
            .map(|dir| Self::new(dir.join("history-v1/native")))
            .ok_or_else(|| io::Error::other("No user data directory"))
    }

    pub fn get(&self, id: AttemptId) -> io::Result<Option<Win>> {
        read_record(&self.dir.join(id.key()), id, WIN_MAGIC)
    }

    fn list_ids(&self) -> io::Result<Vec<AttemptId>> {
        let iter = match fs::read_dir(&self.dir) {
            Ok(iter) => iter,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut ids = Vec::new();
        for (index, entry) in iter.enumerate() {
            if index >= MAX_DIRECTORY_ENTRIES {
                return Err(io::Error::other("History exceeds the directory scan limit"));
            }
            if let Some(id) = entry?.file_name().to_str().and_then(AttemptId::parse_key) {
                ids.push(id);
            }
        }
        Ok(ids)
    }

    /// One bounded pass over native wins. Abandoned attempts are not wins
    /// and need not be read; a malformed or disappearing win fails closed.
    pub fn winning_variants(&self) -> io::Result<std::collections::HashSet<Variant>> {
        let mut variants = std::collections::HashSet::new();
        let helped = self.helped()?;
        for id in self.list_ids()? {
            let win = self
                .get(id)?
                .ok_or_else(|| io::Error::other("Local wins changed while reading history"))?;
            if !helped.covers(&win, self.win_date(id)) {
                variants.insert(win.deal.variant);
            }
        }
        Ok(variants)
    }

    /// Totals of validated native records only, under the same directory cap
    /// as recent history. A failed or concurrently missing record invalidates
    /// the summary instead of reporting silently partial totals.
    pub fn summary(&self) -> io::Result<Summary> {
        Ok(Summary::of(&self.log()?))
    }

    /// Every deal once, by how it ended last, in the order the deals began.
    pub fn log(&self) -> io::Result<Vec<Entry>> {
        let mut log = Vec::new();
        let mut counted = std::collections::HashSet::new();
        let helped = self.helped()?;
        let warned = self.warned();
        // A later win supersedes a loss, and leaving a stuck board is not
        // abandonment. A saved deal that was resumed and won is only a win.
        for outcome in Outcome::RECORDED {
            let (dir, magic) = self.folder(outcome);
            for id in Self::outcome_ids(&dir)? {
                if !counted.insert(id.key()) {
                    continue;
                }
                let path = dir.join(id.key());
                let deal = read_record(&path, id, magic)?.ok_or_else(|| {
                    io::Error::other("Local history changed while reading totals")
                })?;
                let recorded = changed(&path);
                log.push(Entry {
                    outcome: if helped.covers(&deal, recorded) {
                        Outcome::Helped
                    } else {
                        outcome
                    },
                    warned: warned.contains(&id),
                    deal,
                    recorded,
                });
            }
        }
        log.sort_unstable_by_key(|entry| {
            let id = entry.deal.attempt;
            (id.nanos, id.process, id.serial)
        });
        Ok(log)
    }

    fn folder(&self, outcome: Outcome) -> (PathBuf, &'static str) {
        match outcome {
            Outcome::Won => (self.dir.clone(), WIN_MAGIC),
            Outcome::Lost => (self.dir.join("lost"), LOST_MAGIC),
            Outcome::Abandoned => (self.abandoned_dir(), ABANDON_MAGIC),
            Outcome::Helped => (self.dir.join("helped"), HELPED_MAGIC),
        }
    }

    fn abandoned_dir(&self) -> PathBuf {
        self.dir.join("abandoned")
    }

    /// Note that the hidden cards of a deal were shown, before they are.
    pub fn record_helped(&self, mut record: Win) -> io::Result<bool> {
        record.score = None;
        let (dir, magic) = self.folder(Outcome::Helped);
        write_record(&dir, record, magic)
    }

    pub fn helped(&self) -> io::Result<Helped> {
        let (dir, magic) = self.folder(Outcome::Helped);
        let mut helped = Vec::new();
        for id in Self::outcome_ids(&dir)? {
            let path = dir.join(id.key());
            let shown = changed(&path);
            helped.extend(read_record(&path, id, magic)?.map(|record| (record, shown)));
        }
        Ok(Helped(helped))
    }

    /// Note that a deal is played with the warning about lost deals on. It counts
    /// as any other deal.
    pub fn record_warned(&self, mut record: Win) -> io::Result<bool> {
        record.score = None;
        write_record(&self.warned_dir(), record, WARNED_MAGIC)
    }

    /// The attempts that had the warning about lost deals on. It is only a mark, so
    /// the statistics do without it if it cannot be read.
    pub fn warned(&self) -> std::collections::HashSet<AttemptId> {
        let ids = Self::outcome_ids(&self.warned_dir()).unwrap_or_else(|error| {
            eprintln!("Could not read which deals had the warning on: {error}");
            Vec::new()
        });
        ids.into_iter().collect()
    }

    pub fn is_warned(&self, id: AttemptId) -> bool {
        fs::exists(self.warned_dir().join(id.key())).unwrap_or(false)
    }

    fn warned_dir(&self) -> PathBuf {
        self.dir.join("warned")
    }

    pub fn record_lost(&self, record: Win) -> io::Result<bool> {
        write_record(&self.dir.join("lost"), record, LOST_MAGIC)
    }
    fn outcome_ids(dir: &std::path::Path) -> io::Result<Vec<AttemptId>> {
        let iter = match fs::read_dir(dir) {
            Ok(iter) => iter,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut ids = Vec::new();
        for (index, entry) in iter.enumerate() {
            if index >= MAX_DIRECTORY_ENTRIES {
                return Err(io::Error::other("History exceeds the directory scan limit"));
            }
            if let Some(id) = entry?.file_name().to_str().and_then(AttemptId::parse_key) {
                ids.push(id);
            }
        }
        Ok(ids)
    }

    #[cfg(test)]
    fn get_abandoned(&self, id: AttemptId) -> io::Result<Option<Win>> {
        read_record(&self.abandoned_dir().join(id.key()), id, ABANDON_MAGIC)
    }

    /// Persist an abandoned deal once. A deal that was lost, or left before,
    /// and then played on keeps its first record but gets its latest score.
    pub fn record_abandoned(&self, record: Win) -> io::Result<bool> {
        for (dir, magic) in [
            (self.dir.join("lost"), LOST_MAGIC),
            (self.abandoned_dir(), ABANDON_MAGIC),
        ] {
            let path = dir.join(record.attempt.key());
            if let Some(known) = read_record(&path, record.attempt, magic)? {
                if record.score.is_some() && known.score != record.score {
                    replace_record(&dir, record, magic)?;
                }
                return Ok(false);
            }
        }
        write_record(&self.abandoned_dir(), record, ABANDON_MAGIC)
    }

    pub fn win_date(&self, id: AttemptId) -> Option<SystemTime> {
        changed(&self.dir.join(id.key()))
    }

    /// Validate every candidate before moving any records. Retain the original
    /// native directory structure inside each independently recoverable backup.
    pub fn reset(&self, game: Option<Variant>) -> io::Result<()> {
        let mut files = Vec::new();
        for (folder, magic) in [
            ("", WIN_MAGIC),
            ("lost", LOST_MAGIC),
            ("abandoned", ABANDON_MAGIC),
        ] {
            let dir = self.dir.join(folder);
            for id in Self::outcome_ids(&dir)? {
                let path = dir.join(id.key());
                let record = read_record(&path, id, magic)?
                    .ok_or_else(|| io::Error::other("History changed during reset"))?;
                if game.is_none_or(|v| record.deal.variant == v) {
                    files.push((path, folder, id.key()));
                }
            }
        }
        if files.is_empty() {
            return Ok(());
        }
        let backup = self
            .dir
            .join(format!("reset-backup-{}", AttemptId::new().key()));
        fs::create_dir(&backup)?;
        for folder in ["lost", "abandoned"] {
            fs::create_dir(backup.join(folder))?;
        }
        let mut moved = Vec::new();
        for (source, folder, name) in files {
            let target = backup.join(folder).join(name);
            if let Err(error) = fs::rename(&source, &target) {
                for (old, new) in moved.into_iter().rev() {
                    fs::rename(new, old)?;
                }
                return Err(error);
            }
            moved.push((source, target));
        }
        Ok(())
    }

    /// Every deal once, by its best ending, newest start first, optionally only
    /// one outcome. Read-only: no record is rewritten.
    pub fn attempts(&self, only: Option<Outcome>) -> io::Result<Vec<(Win, Outcome)>> {
        let mut found = self.records(only)?;
        let helped = self.helped()?;
        // A deal that was played on after it was lost or left has a record of
        // each ending, and only the best one is listed.
        found.retain(|(deal, listed)| {
            Outcome::RECORDED.into_iter().find_map(|best| {
                let path = self.folder(best).0.join(deal.attempt.key());
                fs::symlink_metadata(&path).ok()?;
                Some(if helped.covers(deal, changed(&path)) {
                    Outcome::Helped
                } else {
                    best
                })
            }) == Some(*listed)
        });
        Ok(found)
    }

    /// Every record of how a deal ended, newest start first.
    fn records(&self, only: Option<Outcome>) -> io::Result<Vec<(Win, Outcome)>> {
        let mut found = Vec::new();
        let helped = self.helped()?;
        let mut listed = std::collections::HashSet::new();
        for outcome in Outcome::RECORDED {
            if only.is_some_and(|wanted| wanted != outcome && wanted != Outcome::Helped) {
                continue;
            }
            let (dir, magic) = self.folder(outcome);
            for id in Self::outcome_ids(&dir)? {
                let path = dir.join(id.key());
                if let Some(record) = read_record(&path, id, magic)? {
                    let outcome = if helped.covers(&record, changed(&path)) {
                        // Once each, by its best ending.
                        if !listed.insert(id.key()) {
                            continue;
                        }
                        Outcome::Helped
                    } else {
                        outcome
                    };
                    if only.is_none_or(|wanted| wanted == outcome) {
                        found.push((record, outcome));
                    }
                }
            }
        }
        found.sort_unstable_by_key(|(win, _)| {
            std::cmp::Reverse((win.attempt.nanos, win.attempt.process, win.attempt.serial))
        });
        found.truncate(MAX_DIRECTORY_ENTRIES);
        Ok(found)
    }

    /// The deals of one game that hold a ranked score, best first. Equal scores
    /// are ordered by fewer moves, then by time, then by the earlier deal.
    pub fn high_scores(&self, variant: Variant) -> io::Result<Vec<(Win, Outcome)>> {
        let mut counted = std::collections::HashSet::new();
        let mut ranked = Vec::new();
        // A win supersedes a loss, and both supersede leaving the deal.
        for outcome in Outcome::RECORDED {
            for (record, _) in self.records(Some(outcome))? {
                if record.deal.variant != variant || !counted.insert(record.attempt.key()) {
                    continue;
                }
                if let Some(score) = record.score.filter(|s| s.ranks(outcome == Outcome::Won)) {
                    ranked.push((score, record, outcome));
                }
            }
        }
        ranked.sort_by(|(a, x, _), (b, y, _)| {
            let order = if a.beats(*b) {
                std::cmp::Ordering::Less
            } else if b.beats(*a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            };
            let tie = |win: &Win| (win.moves, win.elapsed_ms, win.attempt.nanos);
            order.then_with(|| tie(x).cmp(&tie(y)))
        });
        Ok(ranked.into_iter().map(|(_, win, how)| (win, how)).collect())
    }

    /// Simulated Vegas points over all finished deals, apart from `except`,
    /// which is still on the table. Resetting statistics starts over from zero.
    pub fn vegas_total(&self, except: AttemptId) -> io::Result<i64> {
        let mut counted = std::collections::HashSet::from([except.key()]);
        let mut total = 0;
        // A win supersedes a loss, and both supersede leaving the deal. Help
        // cannot earn money, nor save the player from losing it.
        for outcome in Outcome::ALL {
            for (record, _) in self.records(Some(outcome))? {
                if let Some(RecordedScore::Vegas(points)) = record.score {
                    let points = if outcome == Outcome::Helped {
                        points.min(0)
                    } else {
                        points
                    };
                    if counted.insert(record.attempt.key()) {
                        total += points;
                    }
                }
            }
        }
        Ok(total)
    }

    pub fn recent(&self) -> io::Result<Vec<Win>> {
        self.wins(RECENT_LIMIT)
    }
    /// Every win without help.
    pub fn all_wins(&self) -> io::Result<Vec<Win>> {
        let helped = self.helped()?;
        let mut wins = self.wins(MAX_DIRECTORY_ENTRIES)?;
        wins.retain(|win| !helped.covers(win, self.win_date(win.attempt)));
        Ok(wins)
    }
    /// Newest native wins first. Fail rather than report a misleading partial
    /// order if an unusually large directory exceeds the scan budget.
    fn wins(&self, limit: usize) -> io::Result<Vec<Win>> {
        let mut ids = self.list_ids()?;
        ids.sort_unstable_by_key(|id| std::cmp::Reverse((id.nanos, id.process, id.serial)));
        let mut wins = Vec::new();
        for id in ids.into_iter().take(limit) {
            if let Some(win) = self.get(id)? {
                wins.push(win);
            }
        }
        Ok(wins)
    }

    /// True for a newly persisted win; false for an identical record already
    /// on disk. Existing files are never replaced, even if unreadable.
    pub fn record(&self, win: Win) -> io::Result<bool> {
        write_record(&self.dir, win, WIN_MAGIC)
    }
}

const WIN_MAGIC: &str = "SOLGAME-WIN-1";
const LOST_MAGIC: &str = "SOLGAME-LOST-1";
const ABANDON_MAGIC: &str = "SOLGAME-ABANDON-1";
const HELPED_MAGIC: &str = "SOLGAME-HELPED-1";
const WARNED_MAGIC: &str = "SOLGAME-WARNED-1";

fn read_record(path: &std::path::Path, id: AttemptId, magic: &str) -> io::Result<Option<Win>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !meta.is_file() || meta.len() > MAX_RECORD_BYTES {
        return Err(bad_record());
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_RECORD_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        return Err(bad_record());
    }
    decode(id, &bytes, magic).map(Some)
}

/// Check the content of a record from a backup. `folder` is empty for a win.
pub(crate) fn parse_record(folder: &str, name: &str, bytes: &[u8]) -> Option<Win> {
    let magic = match folder {
        "" => WIN_MAGIC,
        "lost" => LOST_MAGIC,
        "abandoned" => ABANDON_MAGIC,
        "helped" => HELPED_MAGIC,
        "warned" => WARNED_MAGIC,
        _ => return None,
    };
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        return None;
    }
    decode(AttemptId::parse_key(name)?, bytes, magic).ok()
}

/// Write a complete hidden record, ready to be published under its own name.
fn stage_record(dir: &std::path::Path, win: Win, magic: &str) -> io::Result<PathBuf> {
    if let Some(score) = win.score {
        validate_score(win.deal.variant, score)?;
    }
    fs::create_dir_all(dir)?;
    let scratch = dir.join(format!(
        ".{}-{}.tmp",
        win.attempt.key(),
        AttemptId::new().key()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&scratch)?;
    let ready = file
        .write_all(encode(win, magic).as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    if let Err(error) = ready {
        let _ = fs::remove_file(scratch);
        return Err(error);
    }
    Ok(scratch)
}

fn replace_record(dir: &std::path::Path, win: Win, magic: &str) -> io::Result<()> {
    let scratch = stage_record(dir, win, magic)?;
    if let Err(error) = fs::rename(&scratch, dir.join(win.attempt.key())) {
        let _ = fs::remove_file(scratch);
        return Err(error);
    }
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(())
}

fn write_record(dir: &std::path::Path, win: Win, magic: &str) -> io::Result<bool> {
    let scratch = stage_record(dir, win, magic)?;
    let dest = dir.join(win.attempt.key());
    // Link rather than rename so a concurrent writer cannot overwrite a
    // prior record. A failed/interrupted write only leaves a hidden temp.
    let result = fs::hard_link(&scratch, &dest);
    let _ = fs::remove_file(scratch);
    match result {
        Ok(()) => {
            #[cfg(unix)]
            File::open(dir)?.sync_all()?;
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            match read_record(&dest, win.attempt, magic)? {
                // Abandonment is first-wins; a win must match exactly.
                Some(_) if magic != WIN_MAGIC => Ok(false),
                Some(existing) if existing == win => Ok(false),
                _ => Err(error),
            }
        }
        Err(error) => Err(error),
    }
}

fn encode(win: Win, magic: &str) -> String {
    let Variant::Spec(game) = win.deal.variant;
    let variant = game.id();
    encode_with_key(win, magic, variant)
}

fn encode_with_key(win: Win, magic: &str, variant: &str) -> String {
    let mut record = format!(
        "{magic}\n{}\n{variant}\n{}\n{}\n{}\n{}\n",
        win.attempt.key(),
        win.deal.shuffle_version,
        win.deal.seed,
        win.elapsed_ms,
        win.moves
    );
    if let Some(score) = win.score {
        let tag = match score {
            RecordedScore::Standard(_) => "standard",
            RecordedScore::Vegas(_) => "vegas",
            RecordedScore::Natural(..) => "natural",
        };
        record.push_str(&format!("{tag} {}\n", score.points()));
    }
    record
}

fn bad_record() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid native game history record",
    )
}

fn validate_score(variant: Variant, score: RecordedScore) -> io::Result<()> {
    let classic = matches!(
        variant,
        Variant::KLONDIKE_DRAW_ONE | Variant::KLONDIKE_DRAW_THREE
    );
    let valid = match score {
        RecordedScore::Standard(points) => classic && points >= 0,
        RecordedScore::Vegas(points) => {
            classic && (-52..=208).contains(&points) && (points + 52) % 5 == 0
        }
        RecordedScore::Natural(kind, points) => {
            let Variant::Spec(game) = variant;
            let spec = game.entry().spec();
            Natural::of(spec) == kind && kind.allows(points, spec.decks)
        }
    };
    valid.then_some(()).ok_or_else(bad_record)
}

fn decode(id: AttemptId, bytes: &[u8], magic: &str) -> io::Result<Win> {
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|_| bad_record())?
        .lines();
    if lines.next() != Some(magic) || lines.next() != Some(id.key().as_str()) {
        return Err(bad_record());
    }
    let key = lines.next();
    let variant = key
        .and_then(SpecGame::from_key)
        .map(Variant::Spec)
        .ok_or_else(bad_record)?;
    fn number<T: std::str::FromStr>(lines: &mut std::str::Lines<'_>) -> io::Result<T> {
        lines
            .next()
            .ok_or_else(bad_record)?
            .parse()
            .map_err(|_| bad_record())
    }
    let mut win = Win {
        attempt: id,
        deal: Deal {
            variant,
            shuffle_version: number(&mut lines)?,
            seed: number(&mut lines)?,
        },
        elapsed_ms: number(&mut lines)?,
        moves: number(&mut lines)?,
        score: None,
    };
    if let Some(line) = lines.next() {
        let (tag, value) = line.split_once(' ').ok_or_else(bad_record)?;
        let points: i64 = value.parse().map_err(|_| bad_record())?;
        let score = match tag {
            "standard" => RecordedScore::Standard(points),
            "vegas" => RecordedScore::Vegas(points),
            "natural" => {
                let Variant::Spec(game) = variant;
                RecordedScore::Natural(Natural::of(game.entry().spec()), points)
            }
            _ => return Err(bad_record()),
        };
        validate_score(variant, score)?;
        win.score = Some(score);
    }
    // Reject noncanonical forms including missing final newline or trailing data.
    // A legacy alias has already passed the same strict key lookup. Validate
    // every other byte against that spelling and write only the canonical key.
    let expected = match (variant, key) {
        (Variant::Spec(game), Some(old)) if game.aliases().any(|alias| alias == old) => {
            encode_with_key(win, magic, old)
        }
        _ => encode(win, magic),
    };
    if expected.as_bytes() == bytes {
        Ok(win)
    } else {
        Err(bad_record())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn history_keys_and_aliases_round_trip_without_collisions() {
        let mut keys = std::collections::HashSet::new();
        for &variant in Variant::all() {
            let win = Attempt::start(Deal {
                variant,
                seed: 5,
                shuffle_version: 1,
            })
            .won(7);
            let canonical = encode(win, WIN_MAGIC);
            assert!(keys.insert(canonical.lines().nth(2).unwrap().to_string()));
            assert_eq!(
                decode(win.attempt, canonical.as_bytes(), WIN_MAGIC).unwrap(),
                win
            );
            let Variant::Spec(game) = variant;
            for alias in game.aliases() {
                assert!(keys.insert(alias.to_string()));
                let old = encode_with_key(win, WIN_MAGIC, alias);
                let read = decode(win.attempt, old.as_bytes(), WIN_MAGIC).unwrap();
                assert_eq!(encode(read, WIN_MAGIC), canonical);
                assert!(decode(win.attempt, old.trim_end().as_bytes(), WIN_MAGIC).is_err());
            }
        }
    }

    #[test]
    fn fresh_deals_wait_and_wins_freeze_the_clock() {
        let mut a = Attempt::start(deal());
        assert_eq!(
            a.elapsed_at(Instant::now() + Duration::from_secs(30)),
            Duration::ZERO
        );
        a.set_clock_paused(false);
        assert!(a.running_since.is_some());
        let win = a.won(9);
        a.set_clock_paused(false);
        assert!(a.running_since.is_none());
        assert_eq!(a.elapsed_ms(), win.elapsed_ms);
    }
    #[test]
    fn help_pause_excludes_wall_time_and_does_not_change_a_resumed_attempt() {
        let start = Instant::now();
        let deal = Deal {
            variant: Variant::from_game_id("freecell").unwrap(),
            seed: 33,
            shuffle_version: 1,
        };
        let id = AttemptId::new();
        let mut attempt = Attempt::resume_unwon(id, deal, 4000);
        attempt.running_since = Some(start);
        attempt.set_clock_paused_at(true, start + Duration::from_millis(1200));
        attempt.set_clock_paused_at(true, start + Duration::from_secs(8));
        assert_eq!(
            attempt.elapsed_at(start + Duration::from_secs(20)),
            Duration::from_millis(5200)
        );
        attempt.set_clock_paused_at(false, start + Duration::from_secs(20));
        attempt.set_clock_paused_at(false, start + Duration::from_secs(22));
        assert_eq!(
            attempt.elapsed_at(start + Duration::from_secs(23)),
            Duration::from_millis(8200)
        );
        assert_eq!(attempt.id(), id);
        assert_eq!(attempt.deal(), deal);
    }

    use super::*;
    fn deal() -> Deal {
        Deal {
            variant: Variant::KLONDIKE_DRAW_THREE,
            shuffle_version: 1,
            seed: 5,
        }
    }

    #[test]
    fn winning_variants_ignores_abandoned_but_refuses_invalid_wins() -> io::Result<()> {
        let win = Attempt::start(deal()).won(7);
        let dir = std::env::temp_dir().join(format!("solgame-unwon-{}", win.attempt.key()));
        let history = History::new(dir.clone());
        assert!(history.winning_variants()?.is_empty());
        assert!(history.record_abandoned(
            Attempt::start(Deal {
                variant: Variant::from_game_id("freecell").unwrap(),
                ..win.deal
            })
            .progress(4)
        )?);
        assert!(history.record(win)?);
        assert_eq!(
            history.winning_variants()?,
            [win.deal.variant].into_iter().collect()
        );
        std::fs::write(dir.join(win.attempt.key()), b"bad win")?;
        assert_eq!(
            history.winning_variants().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn attempts_list_wins_losses_and_abandoned_deals_newest_first_and_filter() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-attempts-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        assert!(history.attempts(None)?.is_empty());
        let win = Attempt::start(deal()).won(11);
        let lost = Attempt::start(deal()).progress(3);
        let abandoned = Attempt::start(deal()).progress(1);
        history.record(win)?;
        history.record_lost(lost)?;
        history.record_abandoned(abandoned)?;
        let all = history.attempts(None)?;
        assert_eq!(
            all.iter().map(|(_, o)| *o).collect::<Vec<_>>(),
            [Outcome::Abandoned, Outcome::Lost, Outcome::Won],
            "newest start first"
        );
        assert_eq!(all[0].0, abandoned);
        assert!(all
            .windows(2)
            .all(|w| w[0].0.attempt.started() >= w[1].0.attempt.started()));
        for outcome in Outcome::RECORDED {
            let only = history.attempts(Some(outcome))?;
            assert_eq!(only.len(), 1);
            assert_eq!(only[0].1, outcome);
        }
        // Listing never rewrites or removes a record.
        assert_eq!(history.attempts(None)?, all);
        assert_eq!(history.summary()?.total.played(), 3);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn reset_keeps_backups_preserves_other_games_and_refuses_corrupt_records() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-stats-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let first = Attempt::start(deal()).won(11);
        let other = Attempt::start(Deal {
            variant: Variant::from_game_id("easthaven").unwrap(),
            ..deal()
        })
        .won(7);
        history.record(first)?;
        history.record(other)?;
        history.record_lost(Attempt::start(deal()).progress(3))?;
        history.record_abandoned(Attempt::start(deal()).progress(1))?;
        let summary = history.summary()?;
        assert_eq!(summary.total.percent(), "50.0%");
        assert_eq!(summary.total.fewest_moves, Some(7));
        assert!(summary.total.last_win.is_some());
        let bad = dir.join(AttemptId::new().key());
        fs::write(&bad, b"bad")?;
        assert!(history.reset(None).is_err());
        assert_eq!(history.get(first.attempt)?, Some(first));
        fs::remove_file(bad)?;
        history.reset(Some(deal().variant))?;
        assert_eq!(history.all_wins()?, vec![other]);
        assert_eq!(history.summary()?.total.played(), 1);
        let backup = fs::read_dir(&dir)?
            .flatten()
            .find(|f| f.file_name().to_string_lossy().starts_with("reset-backup-"))
            .unwrap();
        assert_eq!(History::new(backup.path()).summary()?.total.played(), 3);
        history.reset(None)?;
        assert_eq!(history.summary()?.total.played(), 0);
        fs::remove_dir_all(dir)
    }
    #[test]
    fn summary_counts_all_native_wins_not_just_recent_and_refuses_corruption() -> io::Result<()> {
        let mut native = deal();
        let first = Attempt::start(native).won(50);
        let dir = std::env::temp_dir().join(format!("solgame-stats-{}", first.attempt.key()));
        let history = History::new(dir.clone());
        assert_eq!(
            history.summary()?.for_variant(native.variant),
            WinStats::default()
        );
        let mut wins = vec![Win {
            elapsed_ms: 999,
            ..first
        }];
        for i in 0..RECENT_LIMIT + 1 {
            wins.push(Win {
                elapsed_ms: 10_000 + i as u64,
                ..Attempt::start(native).won(40)
            });
        }
        let pyramid = Variant::from_game_id(solgame_core::engine::pyramid::PYRAMID)
            .expect("Pyramid is a registered spec game");
        native.variant = pyramid;
        wins.push(Win {
            elapsed_ms: 12_345,
            ..Attempt::start(native).won(45)
        });
        for &win in &wins {
            assert!(history.record(win)?);
        }
        assert!(!history.record(wins[0])?);
        std::fs::write(dir.join(".ignored.tmp"), b"not a native record")?;
        assert_eq!(history.recent()?.len(), RECENT_LIMIT);
        assert_eq!(history.all_wins()?.len(), RECENT_LIMIT + 3);
        let summary = history.summary()?;
        assert_eq!(
            summary.for_variant(Variant::KLONDIKE_DRAW_THREE),
            WinStats {
                wins: RECENT_LIMIT + 2,
                quickest_ms: Some(999),
                fewest_moves: Some(40),
                last_win: wins[..wins.len() - 1]
                    .iter()
                    .filter_map(|w| history.win_date(w.attempt))
                    .max(),
                current_streak: RECENT_LIMIT + 2,
                best_streak: RECENT_LIMIT + 2,
                ..WinStats::default()
            }
        );
        assert_eq!(
            summary.for_variant(pyramid),
            WinStats {
                wins: 1,
                quickest_ms: Some(12_345),
                fewest_moves: Some(45),
                last_win: history.win_date(wins.last().unwrap().attempt),
                current_streak: 1,
                best_streak: 1,
                ..WinStats::default()
            }
        );
        assert_eq!(
            summary.for_variant(Variant::from_game_id("freecell").unwrap()),
            WinStats::default()
        );
        std::fs::write(dir.join(first.attempt.key()), b"bad native record")?;
        assert_eq!(
            history.summary().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(history.recent().is_ok()); // Older corruption does not hide the recent list.
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn a_loss_counts_once_and_a_later_win_supersedes_it() -> io::Result<()> {
        let mut attempt = Attempt::start(deal());
        let dir = std::env::temp_dir().join(format!("solgame-lost-{}", attempt.id().key()));
        let history = History::new(dir.clone());
        assert!(history.record_lost(attempt.progress(4))?);
        assert!(!history.record_lost(attempt.progress(8))?);
        assert!(!history.record_abandoned(attempt.progress(6))?);
        let row = history.summary()?.for_variant(deal().variant);
        assert_eq!((row.lost, row.abandoned, row.played()), (1, 0, 1));
        history.record(attempt.won(9))?;
        let row = history.summary()?.for_variant(deal().variant);
        assert_eq!((row.lost, row.wins, row.played()), (0, 1, 1));
        std::fs::remove_dir_all(dir)
    }
    #[test]
    fn abandoned_deals_count_as_played_and_reset_streaks_once() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-abandon-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let win = |moves| Attempt::start(deal()).won(moves);
        let (w1, w2) = (win(30), win(31));
        let gone = Attempt::start(deal()).progress(9);
        let resumed_and_won = Attempt::start(deal());
        let saved_then_abandoned = resumed_and_won.progress(4);
        let w3 = win(32);
        history.record(w1)?;
        history.record(w2)?;
        assert!(history.record_abandoned(gone)?);
        assert!(
            !history.record_abandoned(Win { moves: 99, ..gone })?,
            "first abandonment stands"
        );
        history.record(w3)?;
        // Abandoned once, then resumed and won: counts only as a win.
        history.record_abandoned(saved_then_abandoned)?;
        let mut again = resumed_and_won;
        history.record(again.won(20))?;
        let row = history.summary()?.for_variant(Variant::KLONDIKE_DRAW_THREE);
        assert_eq!((row.wins, row.abandoned, row.played()), (4, 1, 5));
        assert_eq!((row.current_streak, row.best_streak), (2, 2));
        assert_eq!(history.recent()?.len(), 4);
        // The list agrees: the resumed deal is there once, as a win.
        assert_eq!(history.attempts(None)?.len(), 5);
        assert_eq!(
            history.attempts(Some(Outcome::Abandoned))?,
            [(gone, Outcome::Abandoned)]
        );
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn undo_and_rewin_remain_one_attempt_but_replay_is_new() -> io::Result<()> {
        let mut attempt = Attempt::start(deal());
        let win = attempt.won(120);
        let path = std::env::temp_dir().join(format!("solgame-history-{}", win.attempt.key()));
        let history = History::new(path.clone());
        assert_eq!(history.get(attempt.id())?, None);
        assert!(history.record(win)?);
        assert_eq!(attempt.won(124), win);
        assert!(!history.record(attempt.won(124))?);
        assert_eq!(history.get(attempt.id())?, Some(win));
        let other = Attempt::start(deal()).won(120);
        assert_ne!(other.attempt, win.attempt);
        assert!(history.record(other)?);
        assert_eq!(history.recent()?, vec![other, win]);
        assert_eq!(fs::read_dir(&path)?.count(), 2);
        fs::remove_file(path.join(other.attempt.key()))?;
        fs::remove_file(path.join(win.attempt.key()))?;
        fs::remove_dir(path)
    }

    #[test]
    fn spider_profiles_keep_distinct_history_wire_ids_and_statistics() -> io::Result<()> {
        let id = AttemptId::new();
        let data = format!("SOLGAME-WIN-1\n{}\nspider-1\n1\n5\n1234\n42\n", id.key());
        let old = decode(id, data.as_bytes(), WIN_MAGIC)?;
        assert_eq!(
            old.deal.variant,
            Variant::from_game_id("spider-1suit").unwrap()
        );
        // Old records stay readable; new ones use the registry id.
        assert_eq!(
            encode(old, WIN_MAGIC),
            data.replace("spider-1", "spider-1suit")
        );
        let mut two = Attempt::start(Deal {
            variant: Variant::from_game_id("spider-2suit").unwrap(),
            ..old.deal
        });
        let abandoned = two.progress(9);
        let path = std::env::temp_dir().join(format!("solgame-history-suits-{}", id.key()));
        let history = History::new(path.clone());
        assert!(history.record(old)?);
        assert!(history.record_abandoned(abandoned)?);
        let summary = history.summary()?;
        assert_eq!(
            summary
                .for_variant(Variant::from_game_id("spider-1suit").unwrap())
                .wins,
            1
        );
        assert_eq!(
            summary
                .for_variant(Variant::from_game_id("spider-1suit").unwrap())
                .abandoned,
            0
        );
        assert_eq!(
            summary
                .for_variant(Variant::from_game_id("spider-2suit").unwrap())
                .wins,
            0
        );
        assert_eq!(
            summary
                .for_variant(Variant::from_game_id("spider-2suit").unwrap())
                .abandoned,
            1
        );

        let won = two.won(40);
        assert!(encode(won, WIN_MAGIC)
            .lines()
            .any(|line| line == "spider-2suit"));
        assert!(history.record(won)?);
        assert!(!history.record(two.won(41))?);
        assert_eq!(history.get(won.attempt)?, Some(won));
        let summary = history.summary()?;
        assert_eq!(
            summary
                .for_variant(Variant::from_game_id("spider-1suit").unwrap())
                .played(),
            1
        );
        let row = summary.for_variant(Variant::from_game_id("spider-2suit").unwrap());
        assert_eq!((row.wins, row.abandoned, row.played()), (1, 0, 1));
        std::fs::remove_dir_all(path)
    }

    #[test]
    fn mixed_history_preserves_absence_zero_and_variant_specific_bests() -> io::Result<()> {
        let id = AttemptId::new();
        let old = format!("SOLGAME-WIN-1\n{}\nklondike-1\n1\n5\n1234\n42\n", id.key());
        let prior = decode(id, old.as_bytes(), WIN_MAGIC)?;
        assert_eq!(prior.score, None);
        // Rewritten under the registry key; the old spelling stays readable.
        assert_eq!(
            encode(prior, WIN_MAGIC),
            old.replace("klondike-1\n", "klondike-draw1\n")
        );
        for suffix in [
            "vegas 99\n",
            "standard -1\n",
            "standard 015\n",
            "standard 15\nextra\n",
        ] {
            assert!(decode(id, format!("{old}{suffix}").as_bytes(), WIN_MAGIC).is_err());
        }

        let dir = std::env::temp_dir().join(format!("solgame-history-score-{}", id.key()));
        let history = History::new(dir.clone());
        assert!(history.record(prior)?);
        assert_eq!(
            history
                .summary()?
                .for_variant(Variant::KLONDIKE_DRAW_ONE)
                .best_score,
            None
        );
        let scored_win = |variant, points| {
            Attempt::start(Deal {
                variant,
                ..prior.deal
            })
            .won_with_score(30, |_| Some(RecordedScore::Standard(points)))
        };
        let draw_one = scored_win(Variant::KLONDIKE_DRAW_ONE, 0);
        let draw_three = scored_win(Variant::KLONDIKE_DRAW_THREE, 450);
        assert!(history.record(draw_one)?);
        assert!(history.record(draw_three)?);
        assert_eq!(history.get(draw_one.attempt)?, Some(draw_one));
        assert_eq!(history.get(draw_three.attempt)?, Some(draw_three));

        let mut abandoned = Attempt::start(prior.deal).progress(9);
        abandoned.score = Some(RecordedScore::Standard(500));
        assert!(history.record_abandoned(abandoned)?);
        assert_eq!(history.get_abandoned(abandoned.attempt)?, Some(abandoned));
        let lost = Attempt::start(prior.deal).progress(9);
        let lost = Win {
            score: abandoned.score,
            ..lost
        };
        assert!(history.record_lost(lost)?);
        assert_eq!(
            read_record(
                &dir.join("lost").join(lost.attempt.key()),
                lost.attempt,
                LOST_MAGIC
            )?,
            Some(lost)
        );
        let freecell = scored_win(Variant::from_game_id("freecell").unwrap(), 10);
        assert!(history.record(freecell).is_err());
        let summary = history.summary()?;
        assert_eq!(
            summary.for_variant(Variant::KLONDIKE_DRAW_ONE).best_score,
            Some(RecordedScore::Standard(0))
        );
        assert_eq!(
            summary.for_variant(Variant::KLONDIKE_DRAW_THREE).best_score,
            Some(RecordedScore::Standard(450))
        );
        assert_eq!(summary.total.best_score, None);
        assert_eq!(summary.total.played(), 5);
        fs::remove_dir_all(dir)
    }

    #[test]
    fn natural_scores_keep_the_best_result_of_each_game() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-natural-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let deal = |id| Deal {
            variant: Variant::from_game_id(id).unwrap(),
            shuffle_version: 1,
            seed: 5,
        };
        let scored = |id, kind, points| Win {
            score: Some(RecordedScore::Natural(kind, points)),
            ..Attempt::start(deal(id)).progress(9)
        };
        let (spider, golf, pyramid) = ("spider-1suit", "golf-non-wrapping", "pyramid-single-pass");
        for (won, record) in [
            (true, scored(spider, Natural::Spider, 1150)),
            (true, scored(spider, Natural::Spider, 1100)),
            (false, scored(spider, Natural::Spider, 1200)),
            (false, scored(golf, Natural::Golf, 12)),
            (false, scored(golf, Natural::Golf, 4)),
            (false, scored(golf, Natural::Golf, 9)),
            (false, scored(pyramid, Natural::Pyramid, 85)),
            (false, scored(pyramid, Natural::Pyramid, 40)),
        ] {
            if won {
                history.record(record)?;
                assert_eq!(history.get(record.attempt)?, Some(record));
            } else {
                history.record_abandoned(record)?;
                assert_eq!(history.get_abandoned(record.attempt)?, Some(record));
            }
        }
        let summary = history.summary()?;
        for (id, best) in [(spider, 1150), (golf, 4), (pyramid, 85)] {
            let stats = summary.for_variant(deal(id).variant);
            assert_eq!(
                stats.best_score.map(RecordedScore::points),
                Some(best),
                "{id}"
            );
        }
        assert_eq!(summary.total.best_score, None);
        for wrong in [
            scored(golf, Natural::Spider, 5),
            scored(golf, Natural::Golf, 36),
            scored(pyramid, Natural::Pyramid, 41),
            scored("freecell", Natural::Spider, 500),
        ] {
            assert!(history.record_abandoned(wrong).is_err());
        }
        fs::remove_dir_all(dir)
    }

    #[test]
    fn a_win_with_the_warning_on_counts_and_is_marked() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-warned-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let deal = Deal {
            variant: Variant::KLONDIKE_DRAW_ONE,
            shuffle_version: 1,
            seed: 7,
        };
        let (mut plain, mut warned) = (Attempt::start(deal), Attempt::start(deal));
        assert!(history.record_warned(warned.progress(12))?);
        assert!(!history.record_warned(warned.progress(15))?);
        history.record(plain.won(90))?;
        history.record(warned.won(80))?;

        let summary = history.summary()?;
        assert_eq!((summary.total.wins, summary.warned_wins), (2, 1));
        assert!(history.is_warned(warned.id()) && !history.is_warned(plain.id()));
        fs::remove_dir_all(dir)
    }

    #[test]
    fn a_helped_deal_is_listed_but_counts_nowhere() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-helped-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let mut alone = Attempt::start(deal());
        history.record(alone.won(90))?;

        // File times are only so exact.
        let wait = || std::thread::sleep(Duration::from_millis(30));
        wait();
        let mut earlier = Attempt::start(deal());
        let mut open = Attempt::start(deal());
        assert!(history.record_helped(open.progress(12))?);
        assert!(!history.record_helped(open.progress(15))?);
        // Nothing to list until the deal has ended.
        assert_eq!(history.attempts(None)?.len(), 1);
        history.record_lost(open.progress(18))?;
        let win = open.won(20);
        history.record(win)?;
        // Another go at the same deal, now that its cards are known.
        history.record(earlier.won(10))?;
        let mut other = deal();
        other.seed += 1;
        history.record(Attempt::start(other).won(80))?;

        let total = history.summary()?.total;
        assert_eq!((total.wins, total.played()), (2, 2));
        assert_eq!((total.best_streak, total.fewest_moves), (2, Some(80)));
        assert_eq!(history.all_wins()?.len(), 2);
        let helped = history.attempts(Some(Outcome::Helped))?;
        assert_eq!(helped.len(), 2);
        assert_eq!(helped[0], (win, Outcome::Helped));
        assert_eq!(history.attempts(None)?.len(), 4);
        assert_eq!(history.attempts(Some(Outcome::Won))?.len(), 2);
        assert!(history.helped()?.covers(&win, None));
        fs::remove_dir_all(dir)
    }

    #[test]
    fn help_after_a_vegas_loss_does_not_win_the_money_back() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-helped-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let vegas = |points, attempt: &Attempt| Win {
            score: Some(RecordedScore::Vegas(points)),
            ..attempt.progress(9)
        };
        let open = Attempt::start(deal());
        history.record_lost(vegas(-32, &open))?;
        // The same deal once more, with its cards shown, and then the first go
        // is taken up again and won.
        std::thread::sleep(Duration::from_millis(50));
        history.record_helped(Attempt::start(deal()).progress(3))?;
        std::thread::sleep(Duration::from_millis(50));
        history.record(vegas(208, &open))?;
        assert_eq!(history.attempts(None)?[0].1, Outcome::Helped);
        assert_eq!(history.vegas_total(AttemptId::new())?, -32);
        fs::remove_dir_all(dir)
    }

    #[test]
    fn a_win_from_before_the_help_is_listed_once() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-before-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let mut open = Attempt::start(deal());
        let saved = open.progress(4);
        let win = open.won(20);
        history.record(win)?;
        // The same deal with its cards shown, then the old save is loaded and left.
        std::thread::sleep(Duration::from_millis(50));
        history.record_helped(Attempt::start(deal()).progress(3))?;
        std::thread::sleep(Duration::from_millis(50));
        history.record_abandoned(saved)?;
        assert_eq!(history.attempts(None)?, [(win, Outcome::Won)]);
        assert!(history.attempts(Some(Outcome::Helped))?.is_empty());
        assert_eq!(history.summary()?.total.played(), 1);
        fs::remove_dir_all(dir)
    }

    #[test]
    fn a_bad_record_does_not_hide_other_endings() -> io::Result<()> {
        for bad in Outcome::RECORDED {
            let dir = std::env::temp_dir().join(format!("solgame-bad-{}", AttemptId::new().key()));
            let history = History::new(dir.clone());
            history.record(Attempt::start(deal()).won(11))?;
            history.record_lost(Attempt::start(deal()).progress(3))?;
            history.record_abandoned(Attempt::start(deal()).progress(1))?;
            fs::write(history.folder(bad).0.join(AttemptId::new().key()), b"bad")?;
            for outcome in Outcome::RECORDED {
                let listed = history.attempts(Some(outcome));
                assert_eq!(listed.is_err(), outcome == bad, "{outcome:?}, bad {bad:?}");
            }
            assert!(history.attempts(None).is_err());
            fs::remove_dir_all(dir)?;
        }
        Ok(())
    }

    #[test]
    fn the_vegas_total_counts_every_finished_deal_once() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-total-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let vegas = |points| Win {
            score: Some(RecordedScore::Vegas(points)),
            ..Attempt::start(deal()).progress(9)
        };
        let (lost, left, open) = (vegas(-32), vegas(-52), vegas(-2));
        assert_eq!(history.vegas_total(open.attempt)?, 0);
        history.record_abandoned(Win {
            attempt: lost.attempt,
            ..vegas(-52)
        })?;
        history.record_lost(lost)?;
        history.record_abandoned(left)?;
        history.record_lost(open)?;
        history.record(vegas(208))?;
        // Other scores never enter the total.
        history.record(
            Attempt::start(deal()).won_with_score(9, |_| Some(RecordedScore::Standard(700))),
        )?;
        assert_eq!(history.vegas_total(open.attempt)?, 208 - 32 - 52);
        assert_eq!(history.vegas_total(AttemptId::new())?, 208 - 32 - 52 - 2);
        // Undo after a loss, or resume a deal that was left, and play on: the
        // deal still counts once, with its latest points.
        for (deal, points) in [(lost, 8), (left, -12)] {
            let further = Win {
                score: Some(RecordedScore::Vegas(points)),
                ..deal
            };
            assert!(!history.record_abandoned(further)?);
        }
        assert_eq!(history.vegas_total(open.attempt)?, 208 + 8 - 12);
        assert_eq!(history.summary()?.total.lost, 2);
        history.reset(None)?;
        assert_eq!(history.vegas_total(open.attempt)?, 0);
        fs::remove_dir_all(dir)
    }

    #[test]
    fn tagged_vegas_points_round_trip_without_changing_standard_best() -> io::Result<()> {
        let dir =
            std::env::temp_dir().join(format!("solgame-history-vegas-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let standard =
            Attempt::start(deal()).won_with_score(42, |_| Some(RecordedScore::Standard(1)));
        let vegas = Attempt::start(deal()).won_with_score(42, |_| Some(RecordedScore::Vegas(208)));
        let mut lost = Attempt::start(deal()).progress(42);
        lost.score = Some(RecordedScore::Vegas(-52));
        assert!(history.record_lost(lost)?);
        assert!(history.record(vegas)?);
        assert!(history.record(standard)?);
        assert_eq!(history.get(vegas.attempt)?, Some(vegas));
        assert_eq!(
            read_record(
                &dir.join("lost").join(lost.attempt.key()),
                lost.attempt,
                LOST_MAGIC
            )?,
            Some(lost)
        );
        let stats = history.summary()?.for_variant(standard.deal.variant);
        assert_eq!(
            (stats.wins, stats.lost, stats.best_score),
            (2, 1, Some(RecordedScore::Standard(1)))
        );
        fs::remove_dir_all(dir)
    }

    #[test]
    fn old_draw_one_encoding_is_still_readable() -> io::Result<()> {
        let id = AttemptId::new();
        let data = format!("SOLGAME-WIN-1\n{}\nklondike-1\n1\n5\n1234\n42\n", id.key());
        let win = decode(id, data.as_bytes(), WIN_MAGIC)?;
        assert_eq!(win.deal.variant, Variant::KLONDIKE_DRAW_ONE);
        assert_eq!(win.deal.seed, 5);
        assert_eq!(win.elapsed_ms, 1234);
        assert_eq!(win.moves, 42);
        Ok(())
    }

    #[test]
    fn corrupted_and_oversized_records_are_never_replaced() -> io::Result<()> {
        let win = Attempt::start(deal()).won(25);
        let path = std::env::temp_dir().join(format!("solgame-history-{}", win.attempt.key()));
        fs::create_dir(&path)?;
        let record = path.join(win.attempt.key());
        let oversized = vec![b'x'; MAX_RECORD_BYTES as usize + 1];
        let history = History::new(path.clone());
        for bytes in [&b"not a record"[..], &oversized] {
            fs::write(&record, bytes)?;
            assert_eq!(
                history.get(win.attempt).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert!(history.record(win).is_err());
            assert_eq!(fs::read(&record)?, bytes);
            assert_eq!(fs::read_dir(&path)?.count(), 1);
        }
        fs::remove_file(record)?;
        fs::remove_dir(path)
    }
}
