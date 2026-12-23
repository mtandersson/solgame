use crate::palette::palette;
use crate::{
    art::{plate, rgb, text_width, words},
    shortcut_button,
};
use macroquad::prelude::*;
use solgame_app::history::{History, Outcome, RecordedScore, Summary, Variant, Win, WinStats};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const RESET: Rect = Rect::new(386., 528., 160., 35.);
pub(crate) const ALL: Rect = Rect::new(556., 528., 140., 35.);
pub(crate) const SCORES: Rect = Rect::new(819., 528., 130., 35.);
pub(crate) const ROWS: usize = 10;

#[derive(Default)]
pub struct Statistics {
    /// The rows: every built-in game, then the player's own rules that have a record.
    games: Vec<Variant>,
    selected: usize,
    armed: Option<Option<Variant>>,
    failed: bool,
    /// Start date (UTC) of each listed attempt.
    pub dates: Vec<String>,
    /// How each listed attempt ended, parallel to the loaded list.
    pub outcomes: Vec<Outcome>,
    /// Which outcomes the past-deals list shows (None = all).
    pub filter: Option<Outcome>,
    /// The patience on the board when the panel opened, and whether the list is limited to it.
    current: Option<Variant>,
    pub only_current: bool,
    /// The game whose high scores the list shows instead of the past deals.
    pub high_scores: Option<Variant>,
}

fn date(time: Option<SystemTime>) -> String {
    let Some(elapsed) = time.and_then(|t| t.duration_since(UNIX_EPOCH).ok()) else {
        return "—".into();
    };
    // Gregorian civil date from Unix days, using March-based 400-year eras.
    let days = elapsed.as_secs() / 86400 + 719468;
    let era = days / 146097;
    let day = days % 146097;
    let year = (day - day / 1460 + day / 36524 - day / 146096) / 365;
    let ordinal = day - (365 * year + year / 4 - year / 100);
    let m = (5 * ordinal + 2) / 153;
    let d = ordinal - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let y = year + era * 400 + u64::from(month <= 2);
    format!("{y:04}-{month:02}-{d:02}")
}

impl Statistics {
    pub fn open(&mut self, variant: Variant) {
        *self = Self {
            current: Some(variant),
            games: Variant::all().to_vec(),
            ..Self::default()
        };
        self.selected = self.include(variant);
    }

    /// The row of `variant`, added if it is not a built-in game.
    fn include(&mut self, variant: Variant) -> usize {
        self.games
            .iter()
            .position(|v| *v == variant)
            .unwrap_or_else(|| {
                self.games.push(variant);
                self.games.len() - 1
            })
    }
    /// The attempts to list under the current filter, newest start first.
    pub fn load(&mut self, history: &History) -> Result<Vec<Win>, String> {
        // Rows for own rules cover every result, whatever the list below shows.
        // A damaged record of another kind must not hide the list itself.
        for (win, _) in history.attempts(None).unwrap_or_default() {
            self.include(win.deal.variant);
        }
        if let Some(game) = self.high_scores {
            let ranked = history.high_scores(game).map_err(|e| e.to_string())?;
            return Ok(self.list(ranked));
        }
        let mut attempts = history.attempts(self.filter).map_err(|e| e.to_string())?;
        if let Some(variant) = self.current.filter(|_| self.only_current) {
            attempts.retain(|(win, _)| win.deal.variant == variant);
        }
        Ok(self.list(attempts))
    }

    fn list(&mut self, attempts: Vec<(Win, Outcome)>) -> Vec<Win> {
        self.dates = attempts
            .iter()
            .map(|(w, _)| date(Some(w.attempt.started())))
            .collect();
        self.outcomes = attempts.iter().map(|(_, o)| *o).collect();
        attempts.into_iter().map(|(w, _)| w).collect()
    }

    /// List the high scores of the selected game, or go back to past deals.
    pub fn show_high_scores(&mut self, show: bool) {
        self.high_scores = self.games.get(self.selected).copied().filter(|_| show);
    }

    /// All, then wins, losses and abandoned deals, then back to all.
    pub fn cycle_filter(&mut self) {
        self.filter = match self.filter {
            None => Some(Outcome::Won),
            Some(Outcome::Won) => Some(Outcome::Lost),
            Some(Outcome::Lost) => Some(Outcome::Abandoned),
            Some(Outcome::Abandoned) => None,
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
    pub fn input(&mut self, mouse: Vec2, click: bool, history: &History) -> bool {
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
            self.selected = next.min(self.games.len().saturating_sub(1));
            self.failed = false;
        }
        let request = if click && RESET.contains(mouse) {
            self.games.get(self.selected).copied().map(Some)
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
            gold,
        );
        for (i, &game) in self.games.iter().skip(self.start()).take(ROWS).enumerate() {
            let r = row(i);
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
        let hint = if self.failed {
            "Reset failed. Check local files.".to_owned()
        } else if let Some(scope) = self.armed {
            format!(
                "Reset {}? Esc cancels.",
                scope.map_or("all games", Variant::title)
            )
        } else {
            format!(
                "↑ ↓ or scroll · Game {} of {}",
                self.selected + 1,
                self.games.len()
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
    (16. * ((width - 6.) / text_width(text, 16.).max(1.)).min(1.)).floor()
}

/// One type size for the whole header row, so no column title looks out of place.
fn header(y: f32, labels: [&str; 11], color: Color) {
    let size = labels
        .iter()
        .zip(WIDTHS)
        .map(|(text, width)| fit(text, width))
        .fold(16., f32::min);
    let mut x = 62.;
    for (text, width) in labels.into_iter().zip(WIDTHS) {
        words(text, x, y, size, color);
        x += width;
    }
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
    assert!(row(ROWS - 1).y + row(ROWS - 1).h < 490.);
    assert!(!RESET.overlaps(&ALL));
    assert!(!SCORES.overlaps(&ALL));
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::{Attempt, Deal};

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
            .record(Attempt::start(deal(Variant::from_game_id("spider-1suit").unwrap())).won(5))?;
        history.record_lost(
            Attempt::start(deal(Variant::from_game_id("spider-1suit").unwrap())).progress(2),
        )?;
        history.record_abandoned(
            Attempt::start(deal(Variant::from_game_id("easthaven").unwrap())).progress(1),
        )?;
        let mut stats = Statistics::default();
        stats.open(Variant::from_game_id("spider-1suit").unwrap());
        assert_eq!(stats.load(&history).unwrap().len(), 3);
        stats.only_current = true;
        let spider = stats.load(&history).unwrap();
        assert_eq!(spider.len(), 2);
        assert!(spider
            .iter()
            .all(|w| w.deal.variant == Variant::from_game_id("spider-1suit").unwrap()));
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
        let own = Variant::from_game_id("klondike-draw1--d2").unwrap();
        history.record(
            Attempt::start(Deal {
                variant: own,
                shuffle_version: 1,
                seed: 3,
            })
            .won(5),
        )?;
        let mut stats = Statistics::default();
        stats.open(Variant::KLONDIKE_DRAW_ONE);
        assert!(!stats.games.contains(&own));
        stats.load(&history).unwrap();
        stats.load(&history).unwrap();
        assert_eq!(stats.games.iter().filter(|v| **v == own).count(), 1);
        let summary = history.summary()?;
        assert_eq!(summary.for_variant(own).wins, 1);
        assert_eq!(summary.for_variant(Variant::KLONDIKE_DRAW_ONE).played(), 0);
        std::fs::remove_dir_all(dir)
    }
}
