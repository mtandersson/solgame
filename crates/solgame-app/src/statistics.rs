mod charts;

use crate::palette::palette;
use crate::screen_reader::scene;
use crate::toolkit::*;
use crate::{
    art::{fitted, plate, rgb, words},
    shortcut_button,
};
use solgame_app::history::{
    AttemptId, Entry, History, Outcome, RecordedScore, Summary, Win, WinStats,
};
use solgame_app::platform::{local_time, wall_clock};
use solgame_app::spec_game::SpecGame;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const RESET: Rect = Rect::new(386., 528., 160., 35.);
pub(crate) const ALL: Rect = Rect::new(556., 528., 140., 35.);
pub(crate) const SCORES: Rect = Rect::new(819., 528., 130., 35.);
const PERIOD: Rect = Rect::new(270., 124., 152., 36.);
const FILTER: Rect = Rect::new(432., 124., 190., 36.);
const CHARTS: Rect = Rect::new(819., 124., 130., 36.);
pub(crate) const ROWS: usize = 10;

/// When the app was started, which is where "this session" begins.
static STARTED: OnceLock<SystemTime> = OnceLock::new();
pub fn begin_session() {
    STARTED.get_or_init(wall_clock);
}

/// Which games the table lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Games {
    #[default]
    All,
    Played,
    Won,
    NotWon,
}
impl Games {
    fn next(self) -> Self {
        match self {
            Self::All => Self::Played,
            Self::Played => Self::Won,
            Self::Won => Self::NotWon,
            Self::NotWon => Self::All,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::All => "All games",
            Self::Played => "Played",
            Self::Won => "Won",
            Self::NotWon => "Not yet won",
        }
    }
    fn lists(self, stats: WinStats) -> bool {
        match self {
            Self::All => true,
            Self::Played => stats.played() > 0,
            Self::Won => stats.wins > 0,
            Self::NotWon => stats.wins == 0,
        }
    }
}

/// A sorted column. `None` in its place keeps the order of the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sort {
    column: usize,
    down: bool,
}
impl Sort {
    fn new(column: usize) -> Self {
        // The best comes first: many wins, but few seconds and moves.
        let down = !matches!(column, 0 | 7 | 8);
        Self { column, down }
    }

    /// Games without a value come last whichever way the column is sorted.
    fn compare(self, summary: &Summary, a: SpecGame, b: SpecGame) -> Ordering {
        let turned = |order: Ordering| if self.down { order.reverse() } else { order };
        if self.column == 0 {
            return turned(a.title().to_lowercase().cmp(&b.title().to_lowercase()));
        }
        match [a, b].map(|game| self.value(summary.for_variant(game))) {
            [Some(a), Some(b)] => turned(a.total_cmp(&b)),
            [a, b] => b.is_some().cmp(&a.is_some()),
        }
    }

    fn value(self, stats: WinStats) -> Option<f64> {
        let played = stats.played();
        if played == 0 {
            return None;
        }
        let count = |n: usize| Some(n as f64);
        match self.column {
            1 => count(played),
            2 => count(stats.wins),
            3 => Some(stats.wins as f64 / played as f64),
            4 => count(stats.lost),
            5 => count(stats.abandoned),
            6 => count(stats.best_streak),
            7 => stats.quickest_ms.map(|ms| ms as f64),
            8 => stats.fewest_moves.map(|moves| moves as f64),
            9 => stats
                .last_win
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|time| time.as_secs_f64()),
            _ => stats.best_score.map(|score| match score {
                RecordedScore::Vegas(money) => money as f64,
                score => score.overall() as f64,
            }),
        }
    }
}

#[derive(Default)]
pub struct Statistics {
    /// The rows: every built-in game, then the player's own rules that have a record.
    games: Vec<SpecGame>,
    /// The games in the table, filtered and sorted.
    shown: Vec<SpecGame>,
    listed: Games,
    sort: Option<Sort>,
    /// Count only what was recorded since the app was started.
    session: bool,
    /// Every deal once, for the table and the charts.
    log: Vec<Entry>,
    charts: bool,
    /// Whether the charts are about the selected game only.
    one_game: bool,
    span: charts::Span,
    selected: usize,
    armed: Option<Option<SpecGame>>,
    failed: bool,
    /// Start date and local time of each listed attempt.
    pub dates: Vec<String>,
    /// How each listed attempt ended, parallel to the loaded list.
    pub outcomes: Vec<Outcome>,
    /// Whether the warning about lost deals was on, parallel to the loaded list.
    pub warned: Vec<bool>,
    /// Which outcomes the past-deals list shows (None = all).
    pub filter: Option<Outcome>,
    /// The patience on the board when the panel opened, and whether the list is limited to it.
    current: Option<SpecGame>,
    pub only_current: bool,
    /// The game whose high scores the list shows instead of the past deals.
    pub high_scores: Option<SpecGame>,
}

/// Gregorian civil date from Unix days, using March-based 400-year eras.
fn civil(days: u64) -> (u64, u64, u64) {
    let days = days + 719468;
    let era = days / 146097;
    let day = days % 146097;
    let year = (day - day / 1460 + day / 36524 - day / 146096) / 365;
    let ordinal = day - (365 * year + year / 4 - year / 100);
    let m = (5 * ordinal + 2) / 153;
    let d = ordinal - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    (year + era * 400 + u64::from(month <= 2), month, d)
}

fn date(time: Option<SystemTime>) -> String {
    let Some(elapsed) = time.and_then(|t| t.duration_since(UNIX_EPOCH).ok()) else {
        return "—".into();
    };
    let (year, month, day) = civil(elapsed.as_secs() / 86400);
    format!("{year:04}-{month:02}-{day:02}")
}

fn date_and_time(time: SystemTime) -> String {
    let minutes = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 60;
    format!(
        "{} {:02}:{:02}",
        date(Some(time)),
        minutes / 60 % 24,
        minutes % 60
    )
}

impl Statistics {
    pub fn open(&mut self, variant: SpecGame) {
        *self = Self {
            current: Some(variant),
            games: SpecGame::all().to_vec(),
            ..Self::default()
        };
        self.include(variant);
        self.shown = self.games.clone();
        self.select(Some(variant));
    }

    fn select(&mut self, game: Option<SpecGame>) {
        self.selected = self
            .shown
            .iter()
            .position(|shown| Some(*shown) == game)
            .unwrap_or(0);
    }

    fn game(&self) -> Option<SpecGame> {
        self.shown.get(self.selected).copied()
    }

    /// Read the history again and add it up for the chosen period.
    pub fn summarize(&mut self, history: &History) -> Result<Summary, String> {
        self.log = history.log().map_err(|error| error.to_string())?;
        for index in 0..self.log.len() {
            self.include(self.log[index].deal.deal.variant);
        }
        let started = STARTED.get().copied().filter(|_| self.session);
        let summary = Summary::of(
            self.log
                .iter()
                .filter(|entry| started.is_none_or(|start| entry.recorded >= Some(start))),
        );
        self.arrange(&summary);
        Ok(summary)
    }

    fn arrange(&mut self, summary: &Summary) {
        let game = self.game();
        self.shown = self.games.clone();
        self.shown
            .retain(|&game| self.listed.lists(summary.for_variant(game)));
        if let Some(sort) = self.sort {
            self.shown.sort_by(|&a, &b| sort.compare(summary, a, b));
        }
        self.select(game);
    }

    /// The first click on a column shows its best first, the second turns it
    /// round and the third goes back to the order of the library.
    fn sort_by(&mut self, column: usize) {
        self.sort = match self.sort {
            Some(sort) if sort.column == column => (sort == Sort::new(column)).then_some(Sort {
                column,
                down: !sort.down,
            }),
            _ => Some(Sort::new(column)),
        };
    }

    /// The rendered heading and accessible dialog name must agree.
    pub fn title(&self, summary: bool) -> &'static str {
        match (summary, self.high_scores) {
            (true, _) if self.charts => "Charts",
            (true, _) => "Statistics",
            (false, Some(_)) => "High scores",
            (false, None) => "Past deals",
        }
    }

    /// What the numbers on show are about.
    pub fn scope(&self) -> Option<String> {
        if self.charts {
            let game = self.game().filter(|_| self.one_game);
            Some(format!(
                "{} · dates in UTC",
                game.map_or("All games", SpecGame::title)
            ))
        } else {
            self.session
                .then(|| "Deals that ended since Solgame was started".to_owned())
        }
    }
    /// Add a row for `variant` if it is not a built-in game.
    fn include(&mut self, variant: SpecGame) {
        if !self.games.contains(&variant) {
            self.games.push(variant);
        }
    }
    /// The attempts to list under the current filter, newest start first.
    pub fn load(&mut self, history: &History) -> Result<Vec<Win>, String> {
        let warned = history.warned();
        if let Some(game) = self.high_scores {
            let ranked = history.high_scores(game).map_err(|e| e.to_string())?;
            return Ok(self.list(ranked, &warned));
        }
        let mut attempts = history.attempts(self.filter).map_err(|e| e.to_string())?;
        if let Some(variant) = self.current.filter(|_| self.only_current) {
            attempts.retain(|(win, _)| win.deal.variant == variant);
        }
        Ok(self.list(attempts, &warned))
    }

    fn list(&mut self, attempts: Vec<(Win, Outcome)>, warned: &HashSet<AttemptId>) -> Vec<Win> {
        self.warned = attempts
            .iter()
            .map(|(win, _)| warned.contains(&win.attempt))
            .collect();
        self.dates = attempts
            .iter()
            .map(|(w, _)| date_and_time(local_time(w.attempt.started())))
            .collect();
        self.outcomes = attempts.iter().map(|(_, o)| *o).collect();
        attempts.into_iter().map(|(w, _)| w).collect()
    }

    /// List the high scores of the selected game, or go back to past deals.
    pub fn show_high_scores(&mut self, show: bool) {
        self.high_scores = self.game().or(self.current).filter(|_| show);
    }

    /// All, then wins, losses, abandoned and helped deals, then back to all.
    pub fn cycle_filter(&mut self) {
        self.filter = match self.filter {
            None => Some(Outcome::Won),
            Some(Outcome::Won) => Some(Outcome::Lost),
            Some(Outcome::Lost) => Some(Outcome::Abandoned),
            Some(Outcome::Abandoned) => Some(Outcome::Helped),
            Some(Outcome::Helped) => None,
        };
    }

    pub fn game_label(&self) -> &'static str {
        if self.only_current {
            "Game: This (G)"
        } else {
            "Game: All (G)"
        }
    }

    pub fn filter_label(&self) -> String {
        format!("Show: {} (F)", self.filter.map_or("All", Outcome::label))
    }
    pub fn cancel(&mut self) -> bool {
        self.armed.take().is_some()
    }
    fn start(&self) -> usize {
        self.selected / ROWS * ROWS
    }
    /// Whether the history must be read again.
    pub fn input(
        &mut self,
        mouse: Vec2,
        click: bool,
        summary: &Summary,
        history: &History,
    ) -> bool {
        let pressed = |key, rect: Rect| is_key_pressed(key) || click && rect.contains(mouse);
        if pressed(KeyCode::C, CHARTS) {
            self.cancel();
            self.charts = !self.charts;
            return false;
        }
        if self.charts {
            if pressed(KeyCode::P, PERIOD) {
                self.span = self.span.next();
            }
            if pressed(KeyCode::G, FILTER) {
                self.one_game = !self.one_game;
            }
            return false;
        }
        if pressed(KeyCode::S, PERIOD) {
            self.cancel();
            self.session = !self.session;
            // One session has few games, so leave out the rest.
            self.listed = if self.session {
                Games::Played
            } else {
                Games::All
            };
            return true;
        }
        let before = (self.listed, self.sort);
        if pressed(KeyCode::F, FILTER) {
            self.listed = self.listed.next();
        }
        if let Some(column) = click.then(|| column_at(mouse)).flatten() {
            self.sort_by(column);
        }
        let step = isize::from(is_key_pressed(KeyCode::Right))
            - isize::from(is_key_pressed(KeyCode::Left));
        if step != 0 {
            // From no sorting at all, right begins at the first column.
            let from = self
                .sort
                .map_or(if step > 0 { -1 } else { 0 }, |sort| sort.column as isize);
            let column = (from + step).rem_euclid(WIDTHS.len() as isize);
            self.sort = Some(Sort::new(column as usize));
        }
        if let Some(sort) = self
            .sort
            .as_mut()
            .filter(|_| is_key_pressed(KeyCode::Space))
        {
            sort.down = !sort.down;
        }
        if before != (self.listed, self.sort) {
            self.cancel();
            self.arrange(summary);
            // A new order is chosen to see what comes first.
            self.selected = 0;
        }
        let wheel = mouse_wheel().1;
        let mut next = self.selected;
        if is_key_pressed(KeyCode::Up) || wheel > 0. {
            next = next.saturating_sub(1);
        }
        if is_key_pressed(KeyCode::Down) || wheel < 0. {
            next += 1;
        }
        if is_key_pressed(KeyCode::PageUp) {
            next = next.saturating_sub(ROWS);
        }
        if is_key_pressed(KeyCode::PageDown) {
            next += ROWS;
        }
        if click {
            if let Some(i) = (0..ROWS).find(|&i| row(i).contains(mouse)) {
                next = self.start() + i;
            }
        }
        if next != self.selected {
            self.cancel();
            self.selected = next.min(self.shown.len().saturating_sub(1));
            self.failed = false;
        }
        let request = if self.session {
            None
        } else if click && RESET.contains(mouse) {
            self.game().map(Some)
        } else if click && ALL.contains(mouse) {
            Some(None)
        } else {
            None
        };
        if let Some(scope) = request {
            if self.armed == Some(scope) {
                self.cancel();
                self.failed = history.reset(scope).is_err();
                return true;
            }
            self.armed = Some(scope);
            self.failed = false;
        }
        false
    }
    pub fn draw(&self, summary: &Result<Summary, String>, mouse: Vec2) {
        let Ok(summary) = summary else {
            words(
                "Could not verify local history.",
                80.,
                230.,
                22.,
                rgb(palette().ink),
            );
            return;
        };
        let gold = rgb(palette().accent);
        shortcut_button(
            CHARTS,
            if self.charts {
                "Table (C)"
            } else {
                "Charts (C)"
            },
            17.,
            mouse,
        );
        if self.charts {
            let span = format!("Per {} (P)", self.span.label());
            shortcut_button(PERIOD, &span, 17., mouse);
            let game = self.game().filter(|_| self.one_game);
            let label = match game {
                Some(_) => "Game: Selected (G)",
                None => "Game: All (G)",
            };
            shortcut_button(FILTER, label, 17., mouse);
            let log: Vec<_> = self
                .log
                .iter()
                .filter(|entry| entry.outcome != Outcome::Helped)
                .filter(|entry| game.is_none_or(|game| entry.deal.deal.variant == game))
                .collect();
            charts::draw(&log, self.span, wall_clock());
            words(
                "F5 or Esc: return to the deal",
                62.,
                551.,
                16.,
                rgb(palette().muted),
            );
            return;
        }
        shortcut_button(
            PERIOD,
            if self.session {
                "All time (S)"
            } else {
                "This session (S)"
            },
            17.,
            mouse,
        );
        let label = format!("Show: {} (F)", self.listed.label());
        shortcut_button(FILTER, &label, 17., mouse);
        header(
            209.,
            [
                "Game",
                "Played",
                "Won",
                "Win %",
                "Lost",
                "Abandoned",
                "Streak / best",
                "Quickest",
                "Fewest moves",
                "Last win (UTC)",
                "Best score",
            ],
            self.sort,
            mouse,
        );
        if self.shown.is_empty() {
            words("No games here yet.", 62., 240., 18., rgb(palette().ink));
        }
        for (i, &game) in self.shown.iter().skip(self.start()).take(ROWS).enumerate() {
            let r = row(i);
            scene::row(r, self.selected == self.start() + i);
            if self.selected == self.start() + i {
                plate(r, 4., rgb(palette().selected));
            }
            stats(
                r.y + 18.,
                game.title(),
                summary.for_variant(game),
                rgb(palette().ink),
            );
        }
        stats(503., "All games", summary.total, gold);
        shortcut_button(SCORES, "Scores (Enter)", 17., mouse);
        if !self.session {
            shortcut_button(
                RESET,
                if matches!(self.armed, Some(Some(_))) {
                    "Confirm reset"
                } else {
                    "Reset selected"
                },
                17.,
                mouse,
            );
            shortcut_button(
                ALL,
                if self.armed == Some(None) {
                    "Confirm all"
                } else {
                    "Reset all"
                },
                17.,
                mouse,
            );
        }
        let hint = if self.failed {
            "Reset failed. Check local files.".to_owned()
        } else if let Some(scope) = self.armed {
            format!(
                "Reset {}? Esc cancels.",
                scope.map_or("all games", SpecGame::title)
            )
        } else {
            format!(
                "↑ ↓ or scroll · ← → sorts · {} of {}",
                (self.selected + 1).min(self.shown.len()),
                self.shown.len()
            )
        };
        words(&hint, 62., 551., 16., rgb(palette().muted));
    }
}
pub(crate) fn row(i: usize) -> Rect {
    Rect::new(56., 218. + i as f32 * 25., 890., 24.)
}
const WIDTHS: [f32; 11] = [164., 49., 42., 56., 37., 77., 82., 72., 84., 103., 121.];

fn fit(text: &str, width: f32) -> f32 {
    fitted(text, 16., width - 6.)
}

/// The title of a column, which sorts by it.
fn column(index: usize) -> Rect {
    let left: f32 = WIDTHS[..index].iter().sum();
    Rect::new(58. + left, 190., WIDTHS[index], 26.)
}

fn column_at(mouse: Vec2) -> Option<usize> {
    (0..WIDTHS.len()).find(|&index| column(index).contains(mouse))
}

/// One type size for the whole header row, so no column title looks out of place.
fn header(y: f32, labels: [&str; 11], sort: Option<Sort>, mouse: Vec2) {
    let size = labels
        .iter()
        .zip(WIDTHS)
        .map(|(text, width)| fit(text, width))
        .fold(16., f32::min);
    for (index, text) in labels.into_iter().enumerate() {
        let r = column(index);
        let sorted = sort.filter(|sort| sort.column == index);
        if sorted.is_some() || r.contains(mouse) {
            plate(
                Rect::new(r.x, r.y, r.w - 2., r.h),
                4.,
                rgb(if sorted.is_some() {
                    palette().selected
                } else {
                    palette().bar
                }),
            );
        }
        words(text, r.x + 4., y, size, rgb(palette().accent));
        if let Some(sort) = sorted {
            arrow(vec2(r.center().x - 1., r.y + 4.), sort.down);
        }
    }
}

/// A small triangle over the title.
fn arrow(at: Vec2, down: bool) {
    let tip = vec2(0., if down { 3. } else { -3. });
    let side = vec2(5., 0.);
    let color = rgb(palette().accent);
    draw_triangle(at + tip, at - tip - side, at - tip + side, color);
}

fn cells(y: f32, labels: [&str; 11], color: Color) {
    let mut x = 62.;
    for (text, width) in labels.into_iter().zip(WIDTHS) {
        let size = fit(text, width);
        words(text, x, y, size, color);
        x += width;
    }
}
fn stats(y: f32, name: &str, r: WinStats, color: Color) {
    let quickest = r.quickest_ms.map_or("—".into(), |ms| {
        format!("{}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
    });
    cells(
        y,
        [
            name,
            &r.played().to_string(),
            &r.wins.to_string(),
            &r.percent(),
            &r.lost.to_string(),
            &r.abandoned.to_string(),
            &format!("{} / {}", r.current_streak, r.best_streak),
            &quickest,
            &r.fewest_moves.map_or("—".into(), |v| v.to_string()),
            &date(r.last_win),
            &r.best_score.map_or("—".into(), RecordedScore::label),
        ],
        color,
    );
}
#[test]
fn utc_dates_and_layout() {
    assert_eq!(date(Some(UNIX_EPOCH)), "1970-01-01");
    assert_eq!(
        date(Some(UNIX_EPOCH + std::time::Duration::from_secs(951782400))),
        "2000-02-29"
    );
    assert_eq!(
        date_and_time(UNIX_EPOCH + std::time::Duration::from_secs(951782400 + 47_099)),
        "2000-02-29 13:04"
    );
    assert!(row(ROWS - 1).y + row(ROWS - 1).h < 490.);
    assert!(!RESET.overlaps(&ALL));
    assert!(!SCORES.overlaps(&ALL));
    assert!(!PERIOD.overlaps(&FILTER) && !FILTER.overlaps(&CHARTS));
    for index in 0..WIDTHS.len() {
        assert_eq!(column_at(column(index).center()), Some(index));
        assert!(!column(index).overlaps(&row(0)) && !column(index).overlaps(&FILTER));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::{Attempt, Deal};

    #[test]
    fn history_title_tracks_the_visible_view() {
        let mut stats = Statistics::default();
        assert_eq!(stats.title(true), "Statistics");
        stats.charts = true;
        assert_eq!(stats.title(true), "Charts");
        assert_eq!(stats.title(false), "Past deals");
        stats.high_scores = Some(SpecGame::DRAW_ONE);
        assert_eq!(stats.title(false), "High scores");
        stats.charts = false;
        assert_eq!(stats.title(true), "Statistics");
    }

    #[test]
    fn past_deals_filter_by_result_and_by_the_game_on_the_board() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-past-{}", std::process::id()));
        let history = History::new(dir.clone());
        let deal = |variant| Deal {
            variant,
            shuffle_version: 1,
            seed: 3,
        };
        history
            .record(Attempt::start(deal(SpecGame::from_game_id("spider-1suit").unwrap())).won(5))?;
        history.record_lost(
            Attempt::start(deal(SpecGame::from_game_id("spider-1suit").unwrap())).progress(2),
        )?;
        history.record_abandoned(
            Attempt::start(deal(SpecGame::from_game_id("easthaven").unwrap())).progress(1),
        )?;
        let mut stats = Statistics::default();
        stats.open(SpecGame::from_game_id("spider-1suit").unwrap());
        assert_eq!(stats.load(&history).unwrap().len(), 3);
        stats.only_current = true;
        let spider = stats.load(&history).unwrap();
        assert_eq!(spider.len(), 2);
        assert!(spider
            .iter()
            .all(|w| w.deal.variant == SpecGame::from_game_id("spider-1suit").unwrap()));
        stats.cycle_filter();
        let won = stats.load(&history).unwrap();
        assert_eq!(
            (won.len(), stats.outcomes.as_slice()),
            (1, &[Outcome::Won][..])
        );
        stats.only_current = false;
        stats.cycle_filter();
        stats.cycle_filter();
        assert_eq!(stats.filter_label(), "Show: Abandoned (F)");
        assert_eq!(stats.load(&history).unwrap().len(), 1);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn own_rules_get_a_row_of_their_own_apart_from_the_built_in_game() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-own-stats-{}", std::process::id()));
        let history = History::new(dir.clone());
        let own = SpecGame::from_game_id("klondike-draw1--d2").unwrap();
        history.record(
            Attempt::start(Deal {
                variant: own,
                shuffle_version: 1,
                seed: 3,
            })
            .won(5),
        )?;
        let mut stats = Statistics::default();
        stats.open(SpecGame::DRAW_ONE);
        assert!(!stats.games.contains(&own));
        stats.summarize(&history).unwrap();
        stats.summarize(&history).unwrap();
        assert_eq!(stats.games.iter().filter(|v| **v == own).count(), 1);
        let summary = history.summary()?;
        assert_eq!(summary.for_variant(own).wins, 1);
        assert_eq!(summary.for_variant(SpecGame::DRAW_ONE).played(), 0);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn games_can_be_sorted_and_narrowed_down() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-sort-{}", std::process::id()));
        let history = History::new(dir.clone());
        let [spider, easthaven, cruel] =
            ["spider-1suit", "easthaven", "cruel"].map(|id| SpecGame::from_game_id(id).unwrap());
        let start = |variant| {
            Attempt::start(Deal {
                variant,
                shuffle_version: 1,
                seed: 3,
            })
        };
        history.record(start(spider).won(50))?;
        history.record(start(easthaven).won(40))?;
        history.record(start(easthaven).won(90))?;
        history.record_lost(start(cruel).progress(7))?;
        let mut stats = Statistics::default();
        stats.open(cruel);
        let summary = stats.summarize(&history).unwrap();
        assert_eq!(stats.shown, stats.games);
        assert_eq!(stats.game(), Some(cruel));

        stats.sort_by(2);
        stats.arrange(&summary);
        assert_eq!(stats.shown[..3], [easthaven, spider, cruel]);
        assert_eq!(stats.game(), Some(cruel), "the choice follows its row");
        stats.sort_by(2);
        stats.arrange(&summary);
        // Games without any deals stay at the end.
        assert_eq!(stats.shown[..3], [cruel, spider, easthaven]);
        stats.sort_by(2);
        assert_eq!(stats.sort, None);
        stats.sort_by(8);
        stats.arrange(&summary);
        assert_eq!(stats.shown[..2], [easthaven, spider]);

        // An empty table leads to the scores of the game on the board.
        stats.shown.clear();
        stats.show_high_scores(true);
        assert_eq!(stats.high_scores, Some(cruel));

        stats.listed = Games::Won;
        stats.arrange(&summary);
        assert_eq!(stats.shown, [easthaven, spider]);
        stats.listed = Games::NotWon;
        stats.arrange(&summary);
        assert_eq!(stats.shown.len(), stats.games.len() - 2);
        assert!(stats.shown.contains(&cruel));
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn this_session_leaves_out_what_was_recorded_before_it() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("solgame-session-{}", std::process::id()));
        let history = History::new(dir.clone());
        let win = |seed| {
            Attempt::start(Deal {
                variant: SpecGame::DRAW_ONE,
                shuffle_version: 1,
                seed,
            })
            .won(5)
        };
        let old = win(1);
        history.record(old)?;
        for file in std::fs::read_dir(&dir)? {
            let file = std::fs::File::options().write(true).open(file?.path())?;
            file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(86400))?;
        }
        begin_session();
        std::thread::sleep(std::time::Duration::from_millis(20));
        history.record(win(2))?;
        let mut stats = Statistics::default();
        stats.open(SpecGame::DRAW_ONE);
        assert_eq!(stats.summarize(&history).unwrap().total.wins, 2);
        stats.session = true;
        assert_eq!(stats.summarize(&history).unwrap().total.wins, 1);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn fewer_cards_left_is_a_better_golf_score() {
        use solgame_core::scoring::Natural;
        let rank = |score| {
            Sort::new(10).value(WinStats {
                wins: 1,
                best_score: Some(score),
                ..WinStats::default()
            })
        };
        let golf = |left| rank(RecordedScore::Natural(Natural::Golf, left));
        assert!(golf(0) > golf(5) && golf(5) > golf(20));
        assert!(rank(RecordedScore::Vegas(30)) > rank(RecordedScore::Vegas(-52)));
    }
}
