//! Statistics, past deals and high scores: one dialog with three views.
use crate::history_replay::{self, Selection};
use crate::statistics::{self, Statistics};
use crate::toolkit::*;
use crate::ui::history_dialog::{
    history_frame, render_history, HISTORY_CLOSE, HISTORY_FILTER, HISTORY_GAME, HISTORY_VIEW,
};
use crate::{chrome, shortcut};
use solgame_app::history::{History, Summary, Win};
use solgame_app::spec_game::SpecGame;
use solgame_core::scoring::Mode;

/// A deal to play, and the scoring it had if that belongs to the deal.
pub(crate) type Launch = (SpecGame, u64, Option<Mode>);

pub(crate) enum Outcome {
    Open,
    Close,
    Replay(Launch),
}

pub(crate) struct PastDeals {
    stats: Statistics,
    /// Past deals, or one game's high scores.
    list: Result<Vec<Win>, String>,
    /// The statistics, while they are what is shown.
    summary: Option<Result<Summary, String>>,
    selection: Selection,
}

impl PastDeals {
    pub(crate) fn open(
        variant: SpecGame,
        summary: bool,
        history: &std::io::Result<History>,
    ) -> Self {
        let mut stats = Statistics::default();
        stats.open(variant);
        Self {
            summary: summary.then(|| load_totals(history, &mut stats)),
            list: load_list(history, &mut stats),
            stats,
            selection: Selection::default(),
        }
    }

    #[cfg(screen_reader)]
    pub(crate) fn title(&self) -> &'static str {
        self.stats.title(self.summary.is_some())
    }

    /// The statistics are shown, and may be reset.
    pub(crate) fn shows_statistics(&self) -> bool {
        self.summary.is_some()
    }

    fn reload(&mut self, history: &std::io::Result<History>) {
        self.selection = Selection::default();
        self.list = load_list(history, &mut self.stats);
    }

    /// `ask` before the chosen deal replaces the one on the table.
    pub(crate) fn input(
        &mut self,
        pressed: bool,
        ask: bool,
        history: &std::io::Result<History>,
    ) -> Outcome {
        let mouse = history_frame().cursor();
        let hit = |key, rect| shortcut(is_key_pressed(key), pressed, mouse, rect);
        let escape = is_key_pressed(KeyCode::Escape);
        let cancelled = escape && (self.stats.cancel() || self.selection.cancel());
        if hit(chrome::Tool::History.code(), HISTORY_CLOSE) || (escape && !cancelled) {
            return Outcome::Close;
        }
        if escape {
            return Outcome::Open;
        }
        if hit(KeyCode::Tab, HISTORY_VIEW) {
            self.selection.cancel();
            self.stats.cancel();
            // Summary, then past deals, then high scores.
            let was_summary = self.summary.is_some();
            let leave_scores = !was_summary && self.stats.high_scores.is_some();
            if !leave_scores {
                self.stats.show_high_scores(!was_summary);
                self.reload(history);
            }
            self.summary = leave_scores.then(|| load_totals(history, &mut self.stats));
        } else if let Some(Ok(summary)) = &self.summary {
            if hit(KeyCode::Enter, statistics::SCORES) {
                self.stats.cancel();
                self.stats.show_high_scores(true);
                self.reload(history);
                self.summary = None;
            } else if let Ok(store) = history {
                if self.stats.input(mouse, pressed, summary, store) {
                    self.summary = Some(load_totals(history, &mut self.stats));
                    self.reload(history);
                }
            }
        } else if self.summary.is_none() {
            if self.stats.high_scores.is_none() {
                if hit(KeyCode::F, HISTORY_FILTER) && history.is_ok() {
                    self.stats.cycle_filter();
                    self.reload(history);
                }
                if hit(KeyCode::G, HISTORY_GAME) && history.is_ok() {
                    self.stats.only_current = !self.stats.only_current;
                    self.reload(history);
                }
            }
            if let Some(launch) = self.row_input(mouse, pressed, ask) {
                return Outcome::Replay(launch);
            }
        }
        Outcome::Open
    }

    /// Walk the list, or ask to play the chosen deal again.
    fn row_input(&mut self, mouse: Vec2, pressed: bool, ask: bool) -> Option<Launch> {
        let wins = self.list.as_ref().ok()?;
        let selection = &mut self.selection;
        let up = is_key_pressed(KeyCode::Up) || mouse_wheel().1 > 0.;
        let down = is_key_pressed(KeyCode::Down) || mouse_wheel().1 < 0.;
        if is_key_pressed(KeyCode::PageUp) || is_key_pressed(KeyCode::PageDown) {
            selection.page(wins.len(), is_key_pressed(KeyCode::PageDown));
        } else if up || down {
            selection.step(wins.len(), !up);
        } else if let Some(row) = pressed
            .then(|| history_replay::row_at(&wins[selection.start()..], mouse))
            .flatten()
        {
            selection.select(row + selection.start());
        } else if shortcut(
            is_key_pressed(KeyCode::Enter),
            pressed,
            mouse,
            history_replay::BUTTON,
        ) {
            let (game, seed) = selection.request(wins, ask)?;
            return Some((game, seed, selection.replay_scoring(wins)));
        } else if pressed {
            selection.cancel();
        }
        None
    }

    pub(crate) fn draw(&self) {
        render_history(
            &self.stats,
            &self.list,
            self.summary.as_ref(),
            &self.selection,
        );
    }
}

fn load_totals(
    history: &std::io::Result<History>,
    stats: &mut Statistics,
) -> Result<Summary, String> {
    let totals = history
        .as_ref()
        .map_err(ToString::to_string)
        .and_then(|store| stats.summarize(store));
    if let Err(error) = &totals {
        eprintln!("Could not summarize local game history: {error}");
    }
    totals
}

fn load_list(
    history: &std::io::Result<History>,
    stats: &mut Statistics,
) -> Result<Vec<Win>, String> {
    let loaded = history
        .as_ref()
        .map_err(ToString::to_string)
        .and_then(|store| stats.load(store));
    if let Err(error) = &loaded {
        eprintln!("Could not read local game history: {error}");
    }
    loaded
}
