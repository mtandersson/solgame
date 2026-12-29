use crate::toolkit::{Rect, Vec2};
use solgame_app::{
    history::{AttemptId, Deal, RecordedScore, Win},
    spec_game::SpecGame,
};
use solgame_core::scoring::Mode as ScoringMode;

pub const BUTTON: Rect = Rect::new(495., 528., 200., 35.);

pub fn row(index: usize) -> Rect {
    Rect::new(174., 234. + index as f32 * 33., 770., 29.)
}

pub fn row_at(wins: &[Win], mouse: Vec2) -> Option<usize> {
    (0..wins.len().min(PAGE)).find(|&index| row(index).contains(mouse))
}

/// The game to deal again, unless its shuffle has changed since `deal`.
pub fn replay_game(deal: Deal) -> Option<SpecGame> {
    let game = deal.variant;
    (game.shuffle_version() == deal.shuffle_version).then_some(game)
}

#[derive(Default)]
pub struct Selection {
    index: usize,
    armed: Option<AttemptId>,
}

impl Selection {
    pub const fn index(&self) -> usize {
        self.index
    }

    pub const fn armed(&self) -> bool {
        self.armed.is_some()
    }

    pub fn select(&mut self, index: usize) {
        self.index = index;
        self.armed = None;
    }

    pub fn step(&mut self, count: usize, down: bool) {
        if count > 0 {
            self.select((self.index + if down { 1 } else { count - 1 }) % count);
        }
    }

    pub fn cancel(&mut self) -> bool {
        self.armed.take().is_some()
    }

    pub fn request(&mut self, wins: &[Win], ask: bool) -> Option<(SpecGame, u64)> {
        let win = wins.get(self.index)?;
        let profile = replay_game(win.deal)?;
        if self.armed.take() == Some(win.attempt) || !ask {
            Some((profile, win.deal.seed))
        } else {
            self.armed = Some(win.attempt);
            None
        }
    }

    /// The score mode is part of the classic deal's replay identity.
    pub fn replay_scoring(&self, wins: &[Win]) -> Option<ScoringMode> {
        let win = wins.get(self.index)?;
        if matches!(win.deal.variant, SpecGame::DRAW_ONE | SpecGame::DRAW_THREE) {
            Some(win.score.map_or(ScoringMode::None, RecordedScore::mode))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::Attempt;

    fn win(variant: SpecGame, seed: u64) -> Win {
        Attempt::start(Deal {
            variant,
            shuffle_version: 1,
            seed,
        })
        .won(1)
    }

    #[test]
    fn row_select_cancel_and_confirm_do_not_mutate_results() {
        let wins = [
            win(SpecGame::from_game_id("easthaven").unwrap(), 0),
            win(SpecGame::from_game_id("spider-1suit").unwrap(), 28),
        ];
        let snapshot = wins;
        let mut selected = Selection::default();
        selected.select(row_at(&wins, row(1).center()).unwrap());
        assert_eq!(selected.request(&wins, true), None);
        assert!(selected.cancel());
        assert_eq!(selected.request(&wins, true), None);
        let spider = solgame_app::spec_game::SpecGame::from_id("spider-1suit").unwrap();
        assert_eq!(selected.request(&wins, true), Some((spider, 28)));
        selected.step(wins.len(), true);
        assert_eq!(selected.index(), 0);
        assert_eq!(selected.request(&wins, true), None);
        selected.step(wins.len(), true);
        assert!(!selected.armed());
        assert_eq!(wins, snapshot);
        assert!(row_at(&wins, BUTTON.center()).is_none());
    }

    #[test]
    fn vegas_replay_keeps_scoring_mode_for_this_win() {
        let vegas = Win {
            score: Some(RecordedScore::Vegas(208)),
            ..win(SpecGame::DRAW_THREE, 5)
        };
        let old = win(SpecGame::DRAW_THREE, 5);
        let mut selected = Selection::default();
        assert_eq!(selected.request(&[vegas], true), None);
        // Same seed/profile but not the same attempt, so it may not confirm.
        assert_eq!(selected.request(&[old], true), None);
        let spec = solgame_app::spec_game::SpecGame::from_id("klondike-draw3").unwrap();
        let replay = Some((spec, 5));
        assert_eq!(selected.request(&[old], true), replay);
        assert_eq!(selected.replay_scoring(&[old]), Some(ScoringMode::None));
        assert_eq!(selected.request(&[vegas], true), None);
        assert_eq!(selected.request(&[vegas], true), replay);
        assert_eq!(selected.replay_scoring(&[vegas]), Some(ScoringMode::Vegas));
    }

    #[test]
    fn unknown_shuffle_version_cannot_start_a_different_deal() {
        let mut win = win(SpecGame::from_game_id("easthaven").unwrap(), 0);
        win.deal.shuffle_version += 1;
        let mut selected = Selection::default();
        assert_eq!(selected.request(&[win], true), None);
        assert!(!selected.armed());
        assert_eq!(selected.request(&[], true), None);
    }
}

pub const PAGE: usize = 8;
impl Selection {
    pub fn start(&self) -> usize {
        self.index / PAGE * PAGE
    }
    pub fn page(&mut self, len: usize, forward: bool) {
        self.select(if forward {
            (self.index + PAGE).min(len.saturating_sub(1))
        } else {
            self.index.saturating_sub(PAGE)
        });
    }
}

#[test]
fn page_navigation_reaches_every_win() {
    let mut selection = Selection::default();
    selection.page(19, true);
    assert_eq!(selection.start(), 8);
    selection.page(19, true);
    selection.page(19, true);
    assert_eq!(selection.index(), 18);
    selection.page(19, false);
    assert_eq!(selection.start(), 8);
}

#[test]
fn every_catalog_game_resumes_exactly_and_replays_with_a_fresh_attempt() -> std::io::Result<()> {
    use crate::{current_save, launch_deal, PreparedCheckpoint};
    use solgame_app::{
        history::{Attempt, History},
        resume::Store,
    };
    use solgame_core::engine::Game as _;
    let dir = std::env::temp_dir().join(format!("solgame-library-replay-{}", std::process::id()));
    let history = Ok(History::new(dir.join("history")));
    let store = Store::new(dir.join("manual"));
    let mut table = solgame_app::generic_table::GenericTable::new("klondike-draw1", 0).unwrap();
    for &game in SpecGame::all().iter() {
        launch_deal(&mut table, game, 5).unwrap();
        // A deal of a small grid, such as Suit Elevens, can have no moves at all.
        if table.game.legal_actions().is_empty() {
            launch_deal(&mut table, game, 6).unwrap();
        }
        let opening = table.game.clone();
        assert_eq!(opening.spec().id, game.spec().id);
        let mut snapshot = current_save(&table).unwrap();
        snapshot.actions.push(opening.legal_actions()[0]);
        snapshot.elapsed_ms = 42_000;
        store.save_generic(&snapshot)?;
        let saved = PreparedCheckpoint::load(&store, &history, false).unwrap();
        saved.install(&mut table);
        assert_eq!(table.game, snapshot.replay().unwrap(), "{game:?}");
        let resumed = current_save(&table).unwrap();
        assert_eq!(resumed.attempt, snapshot.attempt);
        assert_eq!(resumed.actions, snapshot.actions);
        assert!(resumed.elapsed_ms >= snapshot.elapsed_ms);
        let (old_id, progress) = table.attempt_state();
        let deal = progress.unwrap().deal;
        assert_eq!(deal.variant, game);
        let win = Attempt::start(deal).won(70);
        let records = history.as_ref().unwrap();
        assert!(records.record(win)?);
        let replay = replay_game(win.deal).unwrap();
        launch_deal(&mut table, replay, win.deal.seed).unwrap();
        assert_eq!(table.game, opening);
        let (fresh, _) = table.attempt_state();
        assert_ne!(fresh, old_id);
        assert_ne!(fresh, win.attempt);
        assert_eq!(records.get(win.attempt)?, Some(win));
    }
    std::fs::remove_dir_all(dir)
}
