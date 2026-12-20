//! Native, local completed attempts. A future importer should use a separate
//! store: imported observations do not have a native attempt identity.
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const MAX_RECORD_BYTES: u64 = 256;
const MAX_DIRECTORY_ENTRIES: usize = 10_000;
pub const RECENT_LIMIT: usize = 8;
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttemptId {
    nanos: u128,
    process: u32,
    serial: u64,
}

impl AttemptId {
    pub(crate) fn new() -> Self {
        Self {
            nanos: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            process: std::process::id(),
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

    pub(crate) fn key(self) -> String {
        format!(
            "{:032x}-{:08x}-{:016x}",
            self.nanos, self.process, self.serial
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Variant {
    KlondikeDrawOne,
    KlondikeDrawThree,
    FreeCell,
    SpiderOne,
    PyramidSinglePass,
    GolfNonWrapping,
    SpiderTwo,
    SpiderFour,
    Thoughtful,
    Whitehead,
    Easthaven,
    Yukon,
    Russian,
    Bakers,
    EightOff,
    Seahaven,
    Spiderette,
    FortyThieves,
    CopperGate,
    EveningStar,
    TurningMill,
    Canfield,
    Accordion,
    Clock,
    TriPeaks,
    TwinFalls,
    SunVault,
    HiddenBrook,
    GardenMaze,
    EchoChamber,
    Archipelago,
    RoyalFountain,
    SpringWell,
    AutumnLoop,
    DawnChorus,
    RiverJunction,
    SlateQuarry,
    SpiralCourt,
    KingsFerry,
    StoneOrchard,
    Crosscurrent,
    SunriseRidge,
    Rainfall,
    AmberLock,
    NorthWind,
    RedwoodTrail,
    CrownRelay,
    SilverSpire,
    ThreeKeys,
    LanternWalk,
    GlassArcade,
    Kingfisher,
    PocketParade,
    MirrorHall,
    SnowBridge,
    HarborLights,
    HighMeadow,
    TidalRing,
    PaintedSteps,
    MoonLadder,
    Switchback,
    SilkRoad,
}

impl Variant {
    /// History identity of a shared-engine game, by its registry id.
    pub fn from_game_id(id: &str) -> Option<Self> {
        use solgame_core::engine::spider::SPIDERETTE;
        use solgame_core::engine::{
            freecell::{BAKERS, EIGHT_OFF, FREECELL, SEAHAVEN},
            klondike::{
                EASTHAVEN, KLONDIKE_DRAW1, KLONDIKE_DRAW3, RUSSIAN, THOUGHTFUL, VEGAS_DRAW1,
                VEGAS_DRAW3, WHITEHEAD, YUKON,
            },
        };
        Some(match id {
            solgame_core::engine::forty_thieves::FORTY_THIEVES => Self::FortyThieves,
            solgame_core::engine::forty_thieves::COPPER_GATE => Self::CopperGate,
            solgame_core::engine::forty_thieves::EVENING_STAR => Self::EveningStar,
            solgame_core::engine::forty_thieves::TURNING_MILL => Self::TurningMill,
            solgame_core::engine::canfield::CANFIELD => Self::Canfield,
            solgame_core::engine::accordion::ACCORDION => Self::Accordion,
            solgame_core::engine::clock::CLOCK => Self::Clock,
            solgame_core::engine::tripeaks::TRIPEAKS_NON_WRAPPING => Self::TriPeaks,
            solgame_core::engine::forty_thieves::TWIN_FALLS => Self::TwinFalls,
            solgame_core::engine::forty_thieves::SUN_VAULT => Self::SunVault,
            solgame_core::engine::forty_thieves::HIDDEN_BROOK => Self::HiddenBrook,
            solgame_core::engine::forty_thieves::GARDEN_MAZE => Self::GardenMaze,
            solgame_core::engine::forty_thieves::ECHO_CHAMBER => Self::EchoChamber,
            solgame_core::engine::forty_thieves::ARCHIPELAGO => Self::Archipelago,
            solgame_core::engine::forty_thieves::ROYAL_FOUNTAIN => Self::RoyalFountain,
            solgame_core::engine::forty_thieves::SPRING_WELL => Self::SpringWell,
            solgame_core::engine::forty_thieves::AUTUMN_LOOP => Self::AutumnLoop,
            solgame_core::engine::forty_thieves::DAWN_CHORUS => Self::DawnChorus,
            solgame_core::engine::forty_thieves::RIVER_JUNCTION => Self::RiverJunction,
            solgame_core::engine::forty_thieves::SLATE_QUARRY => Self::SlateQuarry,
            solgame_core::engine::forty_thieves::SPIRAL_COURT => Self::SpiralCourt,
            solgame_core::engine::forty_thieves::KINGS_FERRY => Self::KingsFerry,
            solgame_core::engine::forty_thieves::STONE_ORCHARD => Self::StoneOrchard,
            solgame_core::engine::forty_thieves::CROSSCURRENT => Self::Crosscurrent,
            solgame_core::engine::forty_thieves::SUNRISE_RIDGE => Self::SunriseRidge,
            solgame_core::engine::forty_thieves::RAINFALL => Self::Rainfall,
            solgame_core::engine::forty_thieves::AMBER_LOCK => Self::AmberLock,
            solgame_core::engine::forty_thieves::NORTH_WIND => Self::NorthWind,
            solgame_core::engine::forty_thieves::REDWOOD_TRAIL => Self::RedwoodTrail,
            solgame_core::engine::forty_thieves::CROWN_RELAY => Self::CrownRelay,
            solgame_core::engine::forty_thieves::SILVER_SPIRE => Self::SilverSpire,
            solgame_core::engine::forty_thieves::THREE_KEYS => Self::ThreeKeys,
            solgame_core::engine::forty_thieves::LANTERN_WALK => Self::LanternWalk,
            solgame_core::engine::forty_thieves::GLASS_ARCADE => Self::GlassArcade,
            solgame_core::engine::forty_thieves::KINGFISHER => Self::Kingfisher,
            solgame_core::engine::forty_thieves::POCKET_PARADE => Self::PocketParade,
            solgame_core::engine::forty_thieves::MIRROR_HALL => Self::MirrorHall,
            solgame_core::engine::forty_thieves::SNOW_BRIDGE => Self::SnowBridge,
            solgame_core::engine::forty_thieves::HARBOR_LIGHTS => Self::HarborLights,
            solgame_core::engine::forty_thieves::HIGH_MEADOW => Self::HighMeadow,
            solgame_core::engine::forty_thieves::TIDAL_RING => Self::TidalRing,
            solgame_core::engine::forty_thieves::PAINTED_STEPS => Self::PaintedSteps,
            solgame_core::engine::forty_thieves::MOON_LADDER => Self::MoonLadder,
            solgame_core::engine::forty_thieves::SWITCHBACK => Self::Switchback,
            solgame_core::engine::forty_thieves::SILK_ROAD => Self::SilkRoad,
            KLONDIKE_DRAW1 | VEGAS_DRAW1 => Self::KlondikeDrawOne,
            KLONDIKE_DRAW3 | VEGAS_DRAW3 => Self::KlondikeDrawThree,
            THOUGHTFUL => Self::Thoughtful,
            WHITEHEAD => Self::Whitehead,
            EASTHAVEN => Self::Easthaven,
            YUKON => Self::Yukon,
            RUSSIAN => Self::Russian,
            FREECELL => Self::FreeCell,
            BAKERS => Self::Bakers,
            EIGHT_OFF => Self::EightOff,
            SEAHAVEN => Self::Seahaven,
            SPIDERETTE => Self::Spiderette,
            _ => return None,
        })
    }

    pub const ALL: [Self; 62] = [
        Self::KlondikeDrawOne,
        Self::KlondikeDrawThree,
        Self::FreeCell,
        Self::SpiderOne,
        Self::PyramidSinglePass,
        Self::GolfNonWrapping,
        Self::SpiderTwo,
        Self::SpiderFour,
        Self::Thoughtful,
        Self::Whitehead,
        Self::Easthaven,
        Self::Yukon,
        Self::Russian,
        Self::Bakers,
        Self::EightOff,
        Self::Seahaven,
        Self::Spiderette,
        Self::FortyThieves,
        Self::CopperGate,
        Self::EveningStar,
        Self::TurningMill,
        Self::Canfield,
        Self::Accordion,
        Self::Clock,
        Self::TriPeaks,
        Self::TwinFalls,
        Self::SunVault,
        Self::HiddenBrook,
        Self::GardenMaze,
        Self::EchoChamber,
        Self::Archipelago,
        Self::RoyalFountain,
        Self::SpringWell,
        Self::AutumnLoop,
        Self::DawnChorus,
        Self::RiverJunction,
        Self::SlateQuarry,
        Self::SpiralCourt,
        Self::KingsFerry,
        Self::StoneOrchard,
        Self::Crosscurrent,
        Self::SunriseRidge,
        Self::Rainfall,
        Self::AmberLock,
        Self::NorthWind,
        Self::RedwoodTrail,
        Self::CrownRelay,
        Self::SilverSpire,
        Self::ThreeKeys,
        Self::LanternWalk,
        Self::GlassArcade,
        Self::Kingfisher,
        Self::PocketParade,
        Self::MirrorHall,
        Self::SnowBridge,
        Self::HarborLights,
        Self::HighMeadow,
        Self::TidalRing,
        Self::PaintedSteps,
        Self::MoonLadder,
        Self::Switchback,
        Self::SilkRoad,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::KlondikeDrawOne => "Klondike · Draw one",
            Self::KlondikeDrawThree => "Klondike · Draw three",
            Self::FreeCell => "FreeCell",
            Self::SpiderOne => "Spider · One suit",
            Self::SpiderTwo => "Spider · Two suits",
            Self::SpiderFour => "Spider · Four suits",
            Self::Thoughtful => "Thoughtful",
            Self::Whitehead => "Whitehead",
            Self::Easthaven => "Easthaven",
            Self::Yukon => "Yukon",
            Self::Russian => "Russian Solitaire",
            Self::Bakers => "Baker’s Game",
            Self::EightOff => "Eight Off",
            Self::Seahaven => "Seahaven Towers",
            Self::Spiderette => "Spiderette",
            Self::FortyThieves => "Forty Thieves",
            Self::CopperGate => "Copper Gate",
            Self::EveningStar => "Evening Star",
            Self::TurningMill => "Turning Mill",
            Self::Canfield => "Canfield",
            Self::Accordion => "Accordion",
            Self::Clock => "Clock",
            Self::TriPeaks => "TriPeaks",
            Self::TwinFalls => "Twin Falls",
            Self::SunVault => "Sun Vault",
            Self::HiddenBrook => "Hidden Brook",
            Self::GardenMaze => "Garden Maze",
            Self::EchoChamber => "Echo Chamber",
            Self::Archipelago => "Archipelago",
            Self::RoyalFountain => "Royal Fountain",
            Self::SpringWell => "Spring Well",
            Self::AutumnLoop => "Autumn Loop",
            Self::DawnChorus => "Dawn Chorus",
            Self::RiverJunction => "River Junction",
            Self::SlateQuarry => "Slate Quarry",
            Self::SpiralCourt => "Spiral Court",
            Self::KingsFerry => "Kings Ferry",
            Self::StoneOrchard => "Stone Orchard",
            Self::Crosscurrent => "Crosscurrent",
            Self::SunriseRidge => "Sunrise Ridge",
            Self::Rainfall => "Rainfall",
            Self::AmberLock => "Amber Lock",
            Self::NorthWind => "North Wind",
            Self::RedwoodTrail => "Redwood Trail",
            Self::CrownRelay => "Crown Relay",
            Self::SilverSpire => "Silver Spire",
            Self::ThreeKeys => "Three Keys",
            Self::LanternWalk => "Lantern Walk",
            Self::GlassArcade => "Glass Arcade",
            Self::Kingfisher => "Kingfisher",
            Self::PocketParade => "Pocket Parade",
            Self::MirrorHall => "Mirror Hall",
            Self::SnowBridge => "Snow Bridge",
            Self::HarborLights => "Harbor Lights",
            Self::HighMeadow => "High Meadow",
            Self::TidalRing => "Tidal Ring",
            Self::PaintedSteps => "Painted Steps",
            Self::MoonLadder => "Moon Ladder",
            Self::Switchback => "Switchback",
            Self::SilkRoad => "Silk Road",
            Self::PyramidSinglePass => "Pyramid",
            Self::GolfNonWrapping => "Golf",
        }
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
    /// Best winning Standard score for this exact game variant, never the total row.
    pub best_standard_score: Option<i64>,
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
}

impl Summary {
    pub fn for_variant(&self, variant: Variant) -> WinStats {
        self.by_game.get(&variant).copied().unwrap_or_default()
    }

    /// Record outcomes oldest first so streaks follow play order.
    fn count(&mut self, variant: Variant, win: Option<Win>, lost: bool, date: Option<SystemTime>) {
        let game = self.by_game.entry(variant).or_default();
        if let Some(RecordedScore::Standard(points)) = win.and_then(|win| win.score) {
            game.best_standard_score = game.best_standard_score.max(Some(points));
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
}

impl RecordedScore {
    pub const fn points(self) -> i64 {
        match self {
            Self::Standard(points) | Self::Vegas(points) => points,
        }
    }

    pub const fn mode(self) -> solgame_core::scoring::Mode {
        match self {
            Self::Standard(_) => solgame_core::scoring::Mode::Standard,
            Self::Vegas(_) => solgame_core::scoring::Mode::Vegas,
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Standard(points) => format!("Standard {points}"),
            Self::Vegas(points) => format!("Vegas {points}"),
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

/// A history directory with one immutable record per native attempt.
pub struct History {
    dir: PathBuf,
}

impl History {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn for_user() -> io::Result<Self> {
        fn absolute(key: &str) -> Option<PathBuf> {
            std::env::var_os(key)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        }
        let base = if cfg!(target_os = "windows") {
            absolute("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            absolute("HOME").map(|p| p.join("Library/Application Support"))
        } else {
            absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
        };
        base.map(|path| Self::new(path.join("solgame/history-v1/native")))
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
        for id in self.list_ids()? {
            let win = self
                .get(id)?
                .ok_or_else(|| io::Error::other("Local wins changed while reading history"))?;
            variants.insert(win.deal.variant);
        }
        Ok(variants)
    }

    /// Totals of validated native records only, under the same directory cap
    /// as recent history. A failed or concurrently missing record invalidates
    /// the summary instead of reporting silently partial totals.
    pub fn summary(&self) -> io::Result<Summary> {
        let mut outcomes = Vec::new();
        let mut counted = std::collections::HashSet::new();
        for id in self.list_ids()? {
            let win = self
                .get(id)?
                .ok_or_else(|| io::Error::other("Local history changed while reading totals"))?;
            counted.insert(id.key());
            outcomes.push((id, win, true, false));
        }
        // A later win supersedes a loss. Leaving a stuck board is not abandonment.
        let lost_dir = self.dir.join("lost");
        for id in Self::outcome_ids(&lost_dir)? {
            if !counted.insert(id.key()) {
                continue;
            }
            let record = read_record(&lost_dir.join(id.key()), id, LOST_MAGIC)?
                .ok_or_else(|| io::Error::other("Local history changed while reading totals"))?;
            outcomes.push((id, record, false, true));
        }
        for id in Self::outcome_ids(&self.abandoned_dir())? {
            // A saved deal that was later resumed and won counts only as a win.
            if counted.contains(&id.key()) {
                continue;
            }
            let record = self
                .get_abandoned(id)?
                .ok_or_else(|| io::Error::other("Local history changed while reading totals"))?;
            outcomes.push((id, record, false, false));
        }
        outcomes.sort_unstable_by_key(|(id, _, _, _)| (id.nanos, id.process, id.serial));
        let mut summary = Summary::default();
        for (_, record, is_win, lost) in outcomes {
            summary.count(
                record.deal.variant,
                is_win.then_some(record),
                lost,
                is_win.then(|| self.win_date(record.attempt)).flatten(),
            );
        }
        Ok(summary)
    }

    fn abandoned_dir(&self) -> PathBuf {
        self.dir.join("abandoned")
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

    fn get_abandoned(&self, id: AttemptId) -> io::Result<Option<Win>> {
        read_record(&self.abandoned_dir().join(id.key()), id, ABANDON_MAGIC)
    }

    /// Persist an abandoned deal once. A second call for the same attempt is a
    /// no-op: the first abandonment stands.
    pub fn record_abandoned(&self, record: Win) -> io::Result<bool> {
        if read_record(
            &self.dir.join("lost").join(record.attempt.key()),
            record.attempt,
            LOST_MAGIC,
        )?
        .is_some()
        {
            return Ok(false);
        }
        write_record(&self.abandoned_dir(), record, ABANDON_MAGIC)
    }

    pub fn win_date(&self, id: AttemptId) -> Option<SystemTime> {
        fs::symlink_metadata(self.dir.join(id.key()))
            .ok()?
            .modified()
            .ok()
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

    pub fn recent(&self) -> io::Result<Vec<Win>> {
        self.wins(RECENT_LIMIT)
    }
    pub fn all_wins(&self) -> io::Result<Vec<Win>> {
        self.wins(MAX_DIRECTORY_ENTRIES)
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

fn write_record(dir: &std::path::Path, win: Win, magic: &str) -> io::Result<bool> {
    if let Some(score) = win.score {
        validate_score(win.deal.variant, score)?;
    }
    fs::create_dir_all(dir)?;
    let dest = dir.join(win.attempt.key());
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
    // Link rather than rename so a concurrent writer cannot overwrite a
    // prior record. A failed/interrupted write only leaves a hidden temp.
    let result = ready.and_then(|_| fs::hard_link(&scratch, &dest));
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
                Some(_) if magic == ABANDON_MAGIC || magic == LOST_MAGIC => Ok(false),
                Some(existing) if existing == win => Ok(false),
                _ => Err(error),
            }
        }
        Err(error) => Err(error),
    }
}

fn encode(win: Win, magic: &str) -> String {
    let variant = match win.deal.variant {
        Variant::KlondikeDrawOne => "klondike-1",
        Variant::KlondikeDrawThree => "klondike-3",
        Variant::FreeCell => "freecell",
        Variant::SpiderOne => "spider-1",
        Variant::SpiderTwo => "spider-2",
        Variant::SpiderFour => "spider-4",
        Variant::Thoughtful => "thoughtful",
        Variant::Whitehead => "whitehead",
        Variant::Easthaven => "easthaven",
        Variant::Yukon => "yukon",
        Variant::Russian => "russian",
        Variant::Bakers => "bakers",
        Variant::EightOff => "eight-off",
        Variant::Seahaven => "seahaven-towers",
        Variant::Spiderette => "spiderette",
        Variant::FortyThieves => "forty-thieves",
        Variant::CopperGate => "copper-gate",
        Variant::EveningStar => "evening-star",
        Variant::TurningMill => "turning-mill",
        Variant::Canfield => "canfield",
        Variant::Accordion => "accordion",
        Variant::Clock => "clock",
        Variant::TriPeaks => "tripeaks",
        Variant::TwinFalls => "twin-falls",
        Variant::SunVault => "sun-vault",
        Variant::HiddenBrook => "hidden-brook",
        Variant::GardenMaze => "garden-maze",
        Variant::EchoChamber => "echo-chamber",
        Variant::Archipelago => "archipelago",
        Variant::RoyalFountain => "royal-fountain",
        Variant::SpringWell => "spring-well",
        Variant::AutumnLoop => "autumn-loop",
        Variant::DawnChorus => "dawn-chorus",
        Variant::RiverJunction => "river-junction",
        Variant::SlateQuarry => "slate-quarry",
        Variant::SpiralCourt => "spiral-court",
        Variant::KingsFerry => "kings-ferry",
        Variant::StoneOrchard => "stone-orchard",
        Variant::Crosscurrent => "crosscurrent",
        Variant::SunriseRidge => "sunrise-ridge",
        Variant::Rainfall => "rainfall",
        Variant::AmberLock => "amber-lock",
        Variant::NorthWind => "north-wind",
        Variant::RedwoodTrail => "redwood-trail",
        Variant::CrownRelay => "crown-relay",
        Variant::SilverSpire => "silver-spire",
        Variant::ThreeKeys => "three-keys",
        Variant::LanternWalk => "lantern-walk",
        Variant::GlassArcade => "glass-arcade",
        Variant::Kingfisher => "kingfisher",
        Variant::PocketParade => "pocket-parade",
        Variant::MirrorHall => "mirror-hall",
        Variant::SnowBridge => "snow-bridge",
        Variant::HarborLights => "harbor-lights",
        Variant::HighMeadow => "high-meadow",
        Variant::TidalRing => "tidal-ring",
        Variant::PaintedSteps => "painted-steps",
        Variant::MoonLadder => "moon-ladder",
        Variant::Switchback => "switchback",
        Variant::SilkRoad => "silk-road",
        Variant::PyramidSinglePass => "pyramid-1",
        Variant::GolfNonWrapping => "golf-1",
    };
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
        Variant::KlondikeDrawOne | Variant::KlondikeDrawThree
    );
    let valid = match score {
        RecordedScore::Standard(points) => points >= 0,
        RecordedScore::Vegas(points) => (-52..=208).contains(&points) && (points + 52) % 5 == 0,
    };
    (classic && valid).then_some(()).ok_or_else(bad_record)
}

fn decode(id: AttemptId, bytes: &[u8], magic: &str) -> io::Result<Win> {
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|_| bad_record())?
        .lines();
    if lines.next() != Some(magic) || lines.next() != Some(id.key().as_str()) {
        return Err(bad_record());
    }
    let variant = match lines.next() {
        Some("klondike-1") => Variant::KlondikeDrawOne,
        Some("klondike-3") => Variant::KlondikeDrawThree,
        Some("freecell") => Variant::FreeCell,
        Some("spider-1") => Variant::SpiderOne,
        Some("spider-2") => Variant::SpiderTwo,
        Some("spider-4") => Variant::SpiderFour,
        Some("thoughtful") => Variant::Thoughtful,
        Some("whitehead") => Variant::Whitehead,
        Some("easthaven") => Variant::Easthaven,
        Some("yukon") => Variant::Yukon,
        Some("russian") => Variant::Russian,
        Some("bakers") => Variant::Bakers,
        Some("eight-off") => Variant::EightOff,
        Some("seahaven-towers") => Variant::Seahaven,
        Some("spiderette") => Variant::Spiderette,
        Some("forty-thieves") => Variant::FortyThieves,
        Some("copper-gate") => Variant::CopperGate,
        Some("evening-star") => Variant::EveningStar,
        Some("turning-mill") => Variant::TurningMill,
        Some("canfield") => Variant::Canfield,
        Some("accordion") => Variant::Accordion,
        Some("clock") => Variant::Clock,
        Some("tripeaks") => Variant::TriPeaks,
        Some("twin-falls") => Variant::TwinFalls,
        Some("sun-vault") => Variant::SunVault,
        Some("hidden-brook") => Variant::HiddenBrook,
        Some("garden-maze") => Variant::GardenMaze,
        Some("echo-chamber") => Variant::EchoChamber,
        Some("archipelago") => Variant::Archipelago,
        Some("royal-fountain") => Variant::RoyalFountain,
        Some("spring-well") => Variant::SpringWell,
        Some("autumn-loop") => Variant::AutumnLoop,
        Some("dawn-chorus") => Variant::DawnChorus,
        Some("river-junction") => Variant::RiverJunction,
        Some("slate-quarry") => Variant::SlateQuarry,
        Some("spiral-court") => Variant::SpiralCourt,
        Some("kings-ferry") => Variant::KingsFerry,
        Some("stone-orchard") => Variant::StoneOrchard,
        Some("crosscurrent") => Variant::Crosscurrent,
        Some("sunrise-ridge") => Variant::SunriseRidge,
        Some("rainfall") => Variant::Rainfall,
        Some("amber-lock") => Variant::AmberLock,
        Some("north-wind") => Variant::NorthWind,
        Some("redwood-trail") => Variant::RedwoodTrail,
        Some("crown-relay") => Variant::CrownRelay,
        Some("silver-spire") => Variant::SilverSpire,
        Some("three-keys") => Variant::ThreeKeys,
        Some("lantern-walk") => Variant::LanternWalk,
        Some("glass-arcade") => Variant::GlassArcade,
        Some("kingfisher") => Variant::Kingfisher,
        Some("pocket-parade") => Variant::PocketParade,
        Some("mirror-hall") => Variant::MirrorHall,
        Some("snow-bridge") => Variant::SnowBridge,
        Some("harbor-lights") => Variant::HarborLights,
        Some("high-meadow") => Variant::HighMeadow,
        Some("tidal-ring") => Variant::TidalRing,
        Some("painted-steps") => Variant::PaintedSteps,
        Some("moon-ladder") => Variant::MoonLadder,
        Some("switchback") => Variant::Switchback,
        Some("silk-road") => Variant::SilkRoad,
        Some("pyramid-1") => Variant::PyramidSinglePass,
        Some("golf-1") => Variant::GolfNonWrapping,
        _ => return Err(bad_record()),
    };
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
            _ => return Err(bad_record()),
        };
        validate_score(variant, score)?;
        win.score = Some(score);
    }
    // Reject noncanonical forms including missing final newline or trailing data.
    if encode(win, magic).as_bytes() == bytes {
        Ok(win)
    } else {
        Err(bad_record())
    }
}

#[cfg(test)]
mod tests {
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
            variant: Variant::FreeCell,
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
            variant: Variant::KlondikeDrawThree,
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
                variant: Variant::FreeCell,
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
    fn reset_keeps_backups_preserves_other_games_and_refuses_corrupt_records() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-stats-{}", AttemptId::new().key()));
        let history = History::new(dir.clone());
        let first = Attempt::start(deal()).won(11);
        let other = Attempt::start(Deal {
            variant: Variant::GolfNonWrapping,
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
        native.variant = Variant::PyramidSinglePass;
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
            summary.for_variant(Variant::KlondikeDrawThree),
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
            summary.for_variant(Variant::PyramidSinglePass),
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
        assert_eq!(summary.for_variant(Variant::FreeCell), WinStats::default());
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
        let row = history.summary()?.for_variant(Variant::KlondikeDrawThree);
        assert_eq!((row.wins, row.abandoned, row.played()), (4, 1, 5));
        assert_eq!((row.current_streak, row.best_streak), (2, 2));
        assert_eq!(history.recent()?.len(), 4);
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
        assert_eq!(old.deal.variant, Variant::SpiderOne);
        assert_eq!(encode(old, WIN_MAGIC), data);
        let mut two = Attempt::start(Deal {
            variant: Variant::SpiderTwo,
            ..old.deal
        });
        let abandoned = two.progress(9);
        let path = std::env::temp_dir().join(format!("solgame-history-suits-{}", id.key()));
        let history = History::new(path.clone());
        assert!(history.record(old)?);
        assert!(history.record_abandoned(abandoned)?);
        let summary = history.summary()?;
        assert_eq!(summary.for_variant(Variant::SpiderOne).wins, 1);
        assert_eq!(summary.for_variant(Variant::SpiderOne).abandoned, 0);
        assert_eq!(summary.for_variant(Variant::SpiderTwo).wins, 0);
        assert_eq!(summary.for_variant(Variant::SpiderTwo).abandoned, 1);

        let won = two.won(40);
        assert!(encode(won, WIN_MAGIC)
            .lines()
            .any(|line| line == "spider-2"));
        assert!(history.record(won)?);
        assert!(!history.record(two.won(41))?);
        assert_eq!(history.get(won.attempt)?, Some(won));
        let summary = history.summary()?;
        assert_eq!(summary.for_variant(Variant::SpiderOne).played(), 1);
        let row = summary.for_variant(Variant::SpiderTwo);
        assert_eq!((row.wins, row.abandoned, row.played()), (1, 0, 1));
        std::fs::remove_dir_all(path)
    }

    #[test]
    fn mixed_history_preserves_absence_zero_and_variant_specific_bests() -> io::Result<()> {
        let id = AttemptId::new();
        let old = format!("SOLGAME-WIN-1\n{}\nklondike-1\n1\n5\n1234\n42\n", id.key());
        let prior = decode(id, old.as_bytes(), WIN_MAGIC)?;
        assert_eq!(prior.score, None);
        assert_eq!(encode(prior, WIN_MAGIC), old);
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
                .for_variant(Variant::KlondikeDrawOne)
                .best_standard_score,
            None
        );
        let scored_win = |variant, points| {
            Attempt::start(Deal {
                variant,
                ..prior.deal
            })
            .won_with_score(30, |_| Some(RecordedScore::Standard(points)))
        };
        let draw_one = scored_win(Variant::KlondikeDrawOne, 0);
        let draw_three = scored_win(Variant::KlondikeDrawThree, 450);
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
        let freecell = scored_win(Variant::FreeCell, 10);
        assert!(history.record(freecell).is_err());
        let summary = history.summary()?;
        assert_eq!(
            summary
                .for_variant(Variant::KlondikeDrawOne)
                .best_standard_score,
            Some(0)
        );
        assert_eq!(
            summary
                .for_variant(Variant::KlondikeDrawThree)
                .best_standard_score,
            Some(450)
        );
        assert_eq!(summary.total.best_standard_score, None);
        assert_eq!(summary.total.played(), 5);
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
            (stats.wins, stats.lost, stats.best_standard_score),
            (2, 1, Some(1))
        );
        fs::remove_dir_all(dir)
    }

    #[test]
    fn old_draw_one_encoding_is_still_readable() -> io::Result<()> {
        let id = AttemptId::new();
        let data = format!("SOLGAME-WIN-1\n{}\nklondike-1\n1\n5\n1234\n42\n", id.key());
        let win = decode(id, data.as_bytes(), WIN_MAGIC)?;
        assert_eq!(win.deal.variant, Variant::KlondikeDrawOne);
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
