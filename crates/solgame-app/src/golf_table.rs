use crate::board::{BoardLayout, Zone};
pub use crate::golf_game::GolfGame as Game;
use crate::history::{AttemptId, Win};
use crate::{generic_table::GenericTable, history::History, resume::Checkpoint};
use macroquad::prelude::{KeyCode, Vec2};
use solgame_core::engine::{golf::GOLF_NON_WRAPPING, save::SaveGame};
use solgame_core::golf::{Action, MoveError, Outcome, Profile};
use std::io;

pub const LAYOUT: BoardLayout = BoardLayout::KLONDIKE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Stock,
    Column(usize),
}

pub struct GolfTable {
    game: Game,
}

impl GolfTable {
    pub fn new(seed: u64) -> Self {
        let mut game = Game::new(seed, Profile::NonWrapping);
        game.table.message = "Move an exposed card one rank above or below the waste.";
        Self { game }
    }

    pub fn save(&self) -> io::Result<SaveGame> {
        if self.game.outcome() != Outcome::InProgress {
            return Err(io::Error::other("Only in-progress Golf deals can be saved"));
        }
        self.game.table.save()
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        crate::save_bridge::save_to_checkpoint(&self.save()?)
    }

    pub fn progress(&self) -> Win {
        self.game.table.progress()
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.game
            .table
            .set_clock_paused(paused || self.game.outcome() != Outcome::InProgress);
    }
    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        self.game.table.attempt_state()
    }
    pub fn observe_win(&mut self) -> Option<Win> {
        self.game.table.observe_win()
    }
    pub fn from_save(save: SaveGame, history: &History) -> io::Result<Self> {
        if save.deal.game.as_str() != GOLF_NON_WRAPPING || save.standard_score {
            return Err(io::Error::other("Expected an unscored Golf save"));
        }
        let game = Game::from_table(
            GenericTable::from_save(save, history)?,
            Profile::NonWrapping,
        );
        if game.outcome() != Outcome::InProgress {
            return Err(io::Error::other("Expected an unfinished Golf deal"));
        }
        Ok(Self { game })
    }

    pub const fn game(&self) -> &Game {
        &self.game
    }
    pub fn focus(&self) -> Spot {
        match self.game.table.ordinal(self.game.table.focus) {
            0 => Spot::Stock,
            n => Spot::Column(n - 1),
        }
    }

    pub fn is_stuck(&self) -> bool {
        self.game.outcome() == Outcome::Stuck
    }
    /// What the status bar says about focus and the last move.
    pub fn announcement(&self) -> String {
        self.game.table.announcement()
    }
    pub fn status(&self) -> &'static str {
        match self.game.outcome() {
            Outcome::Won => "You won! Every column is clear.",
            Outcome::Stuck => "No legal moves left. Undo, replay, or start a new deal.",
            Outcome::InProgress => self.game.table.message,
        }
    }

    pub fn click(&mut self, mouse: Vec2) -> bool {
        if let Some(spot) = hit(&self.game, mouse) {
            self.activate(spot);
            true
        } else {
            false
        }
    }

    fn activate(&mut self, spot: Spot) {
        self.game.table.focus = self.game.table.at(match spot {
            Spot::Stock => 0,
            Spot::Column(c) => c + 1,
        });
        let action = match spot {
            Spot::Stock => Action::Draw,
            Spot::Column(column) => Action::Play { column },
        };
        let _ = self.execute(action);
    }

    /// The common validated move path for desktop and headless players.
    pub fn execute(&mut self, action: Action) -> Result<(), MoveError> {
        self.game.table.stop_autoplay();
        let result = self.game.apply(action);
        if result.is_err() {
            crate::feedback::rejected();
        }
        self.game.table.message = match &result {
            Ok(()) => {
                if action == Action::Draw {
                    "Drew one card from the stock."
                } else {
                    "Moved to the waste."
                }
            }
            Err(MoveError::EmptyStock) => "The stock is empty. There is no redeal.",
            Err(MoveError::EmptyColumn) => "This column is empty.",
            Err(MoveError::NotAdjacent) => "Choose a card one rank above or below the waste.",
            Err(_) => "That move is not legal.",
        };
        result
    }

    pub fn keys(&mut self, pressed: impl Fn(KeyCode) -> bool, shift: bool) -> bool {
        use KeyCode::*;
        if pressed(D) {
            self.activate(Spot::Stock);
        } else if pressed(Enter) || pressed(Space) {
            self.activate(self.focus());
        } else if pressed(Tab) || pressed(Left) || pressed(Right) {
            self.game
                .table
                .change_pile(if pressed(Left) || (pressed(Tab) && shift) {
                    -1
                } else {
                    1
                });
        } else {
            return false;
        }
        true
    }

    pub fn autoplay_enabled(&self) -> bool {
        self.game.table.autoplay_enabled()
    }

    pub fn autoplay_running(&self) -> bool {
        self.game.table.autoplay
    }

    pub fn toggle_autoplay(&mut self) {
        self.game.table.toggle_autoplay();
    }

    pub fn inherit_autoplay(&mut self, enabled: bool, new_deal: bool) {
        self.game.table.inherit_autoplay(enabled, new_deal);
    }

    pub fn advance_autoplay(&mut self, now: f64, blocked: bool) {
        self.game.advance_autoplay(now, blocked);
    }

    pub fn undo(&mut self) {
        self.game.undo();
    }
    pub fn redo(&mut self) {
        self.game.redo();
    }
    pub fn can_redo(&self) -> bool {
        self.game.can_redo()
    }

    pub fn replay(&mut self) {
        self.replace_deal(self.game.seed());
    }

    pub fn new_deal(&mut self) {
        self.replace_deal(self.game.seed().wrapping_add(1));
    }

    fn replace_deal(&mut self, seed: u64) {
        let choice = self.autoplay_enabled();
        *self = Self::new(seed);
        self.inherit_autoplay(choice, true);
    }
}

fn hit(game: &Game, mouse: Vec2) -> Option<Spot> {
    if LAYOUT.slot(Zone::Stock)?.contains(mouse) {
        return Some(Spot::Stock);
    }
    let (column, index) = LAYOUT.hit_tableau(game, mouse)?;
    (game.view().columns[column].len() == index + 1).then_some(Spot::Column(column))
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;
    use solgame_core::golf::COLUMNS;

    #[test]
    fn golf_golden_saves_resume_and_undo_without_rewriting() -> io::Result<()> {
        use crate::resume::{Saved, Store};
        // Both files were written by 335ee76 with the same fixed attempt ID.
        let root = std::env::temp_dir().join(format!("golf-golden-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        let history = History::new(root.join("history"));
        let path = root.join("save");
        let store = Store::new(path.clone());
        let mut expected = GolfTable::new(0);
        expected.execute(Action::Play { column: 5 }).unwrap();
        let current = include_bytes!("../tests/fixtures/golf.v3");
        for bytes in [
            include_bytes!("../tests/fixtures/golf.v2").as_slice(),
            current.as_slice(),
        ] {
            std::fs::write(&path, bytes)?;
            let Some(Saved::Generic(save)) = store.load_any()? else {
                panic!("missing save")
            };
            assert_eq!(save.encode().unwrap(), current);
            let mut table = GolfTable::from_save(save, &history)?;
            assert_eq!(table.focus(), Spot::Stock);
            assert_eq!(table.progress().moves, 2);
            assert_eq!(table.progress().attempt.to_bytes(), [1; 28]);
            assert!(table.progress().elapsed_ms >= 1234);
            table.undo();
            assert_eq!(table.game(), expected.game());
            table.redo();
            assert_eq!(table.save()?.actions.len(), 2);
            assert_eq!(std::fs::read(&path)?, bytes);
            let truncated = &bytes[..bytes.len() - 1];
            std::fs::write(&path, truncated)?;
            assert!(store.load_any().is_err());
            assert_eq!(std::fs::read(&path)?, truncated);
        }
        std::fs::remove_dir_all(root)
    }

    #[test]
    fn golf_focus_space_and_exhausted_stock() {
        let mut table = GolfTable::new(0);
        for col in 0..COLUMNS {
            table.keys(|k| k == KeyCode::Right, false);
            assert_eq!(table.focus(), Spot::Column(col));
        }
        table.keys(|k| k == KeyCode::Left, false);
        assert_eq!(table.focus(), Spot::Column(5));
        table.keys(|k| k == KeyCode::Space, false);
        assert_eq!(table.game().move_count(), 1);
        for _ in 0..16 {
            table.keys(|k| k == KeyCode::D, false);
        }
        assert_eq!(table.focus(), Spot::Stock);
        assert_eq!(table.game().view().stock_count, 0);
        let before = table.game().rules().clone();
        assert!(table.keys(|k| k == KeyCode::D, false));
        assert_eq!(table.game().rules(), &before);
        table.undo();
        assert_eq!(table.game().view().stock_count, 1);
    }

    #[test]
    fn seeded_winning_fixture_runs_through_mouse_and_keyboard_and_rewinds() {
        let mut table = GolfTable::new(0);
        let initial = Game::new(0, Profile::NonWrapping);
        let fixture = include_str!("../../solgame-core/tests/fixtures/golf-seed-0.replay");
        for (index, token) in fixture.split_whitespace().enumerate() {
            let mouse = index % 2 == 0;
            let target = if token == "D" {
                Spot::Stock
            } else {
                Spot::Column(token.parse().unwrap())
            };
            if mouse {
                let rect = match target {
                    Spot::Stock => LAYOUT.slot(Zone::Stock).unwrap(),
                    Spot::Column(column) => *LAYOUT.column(&table.game, column).last().unwrap(),
                };
                assert!(table.click(vec2(rect.x + 5., rect.y + 5.)));
            } else if target == Spot::Stock {
                assert!(table.keys(|key| key == KeyCode::D, false));
            } else {
                for _ in 0..=COLUMNS {
                    if table.focus() == target {
                        break;
                    }
                    assert!(table.keys(|key| key == KeyCode::Tab, false));
                }
                assert_eq!(table.focus(), target);
                assert!(table.keys(|key| key == KeyCode::Enter, false));
            }
            assert_eq!(table.game().move_count(), index + 1);
        }
        assert_eq!(table.game().move_count(), 51);
        assert!(table.status().starts_with("You won"));
        for _ in 0..51 {
            table.undo();
        }
        assert_eq!(table.game, initial);
        table.replay();
        assert!(table.keys(|key| key == KeyCode::Tab, true));
        assert_eq!(table.focus(), Spot::Column(COLUMNS - 1));
        table.keys(|key| key == KeyCode::D, false);
        table.replay();
        assert_eq!(table.game, initial);
        table.new_deal();
        assert_eq!(table.game().seed(), 1);
    }

    #[test]
    fn native_golf_auto_waits_for_stock_then_resumes_and_refreshes_the_board() -> io::Result<()> {
        use solgame_core::engine::assist;

        let mut table = GolfTable::new(0);
        let fixture = include_str!("../../solgame-core/tests/fixtures/golf-seed-0.replay");
        let actions: Vec<_> = fixture
            .split_whitespace()
            .map(|token| match token {
                "D" => Action::Draw,
                _ => Action::Play {
                    column: token.parse().unwrap(),
                },
            })
            .collect();
        let last_draw = actions.iter().rposition(|&a| a == Action::Draw).unwrap();
        for &action in &actions[..last_draw] {
            table.execute(action).unwrap();
        }

        table.toggle_autoplay();
        table.advance_autoplay(0., false);
        assert!(table.autoplay_enabled() && table.autoplay_running());
        assert_eq!(table.game().view().stock_count, 1);
        assert_eq!(table.game().move_count(), last_draw);
        assert!(table.keys(|key| key == KeyCode::D, false));
        assert_eq!(table.game().view().stock_count, 0);
        assert!(!table.autoplay_running());

        let mut manual = actions[last_draw + 1..].iter();
        let plan = loop {
            if let Some(plan) = assist::target_finish_plan(table.game().rules()) {
                break plan;
            }
            table
                .execute(
                    *manual
                        .next()
                        .expect("a proven finish before the final move"),
                )
                .unwrap();
        };
        let history = History::new(std::env::temp_dir().join("solgame-golf-auto-test"));
        let mut expected = GolfTable::from_save(table.save()?, &history)?;
        let attempt = table.attempt_state().0;
        expected.inherit_autoplay(true, false);
        expected.advance_autoplay(0., false);
        assert!(!expected.autoplay_running());
        assert_eq!(expected.game(), table.game());
        let before = table.game().move_count();
        table.advance_autoplay(1., true);
        assert!(!table.autoplay_running());
        table.advance_autoplay(2., false);
        assert!(table.autoplay_running());
        assert_eq!(table.game().move_count(), before);
        for (i, action) in plan.into_iter().enumerate() {
            expected
                .execute(expected.game().legacy_for(action).unwrap())
                .unwrap();
            table.advance_autoplay(3. + 10. * i as f64, false);
            assert_eq!(table.game().move_count(), before + i + 1);
            // The cached view backs the native board and must track every Auto move.
            assert_eq!(table.game().view(), expected.game().view());
        }
        assert_eq!(table.game().outcome(), Outcome::Won);
        assert_eq!(table.observe_win().unwrap().attempt, attempt);
        assert!(table.observe_win().is_none());
        table.undo();
        assert_eq!(table.game().outcome(), Outcome::InProgress);
        assert!(table.autoplay_enabled() && !table.autoplay_running());
        table.advance_autoplay(100., false);
        assert_eq!(table.game().outcome(), Outcome::InProgress);
        table.replay();
        assert!(table.autoplay_enabled() && table.autoplay_running());
        assert_eq!(table.game().seed(), 0);
        table.new_deal();
        assert!(table.autoplay_enabled() && table.autoplay_running());
        assert_eq!(table.game().seed(), 1);
        Ok(())
    }

    #[test]
    fn native_golf_auto_waits_if_a_legal_move_is_not_a_proven_finish() {
        use solgame_core::engine::assist;

        let mut table = (0..32)
            .find_map(|seed| {
                let mut candidate = GolfTable::new(seed);
                while candidate.execute(Action::Draw).is_ok() {}
                (!candidate.game().legal_actions().is_empty()
                    && assist::target_finish_plan(candidate.game().rules()).is_none())
                .then_some(candidate)
            })
            .expect("seed with a legal move, but no proven finish, after exhausting stock");
        let before = table.game().rules().clone();
        table.toggle_autoplay();
        for time in [0., 1., 5.] {
            table.advance_autoplay(time, false);
            assert_eq!(table.game().rules(), &before);
            assert!(table.autoplay_enabled() && table.autoplay_running());
        }
    }

    #[test]
    fn buried_or_covered_clicks_do_not_play_and_stuck_is_not_a_win() {
        let mut table = GolfTable::new(0);
        let covered = LAYOUT.column(&table.game, 0)[0];
        assert!(!table.click(vec2(covered.x + 5., covered.y + 5.)));
        assert_eq!(table.game().move_count(), 0);
        let waste = LAYOUT.slot(Zone::Waste).unwrap();
        assert!(!table.click(waste.center()));
        let mut game = Game::new(1, Profile::NonWrapping);
        while let Some(action) = game.legal_actions().last().copied() {
            game.apply(action).unwrap();
        }
        assert_eq!(game.outcome(), Outcome::Stuck);
        table.game = game;
        assert!(table.status().starts_with("No legal moves"));
    }

    #[test]
    fn golf_announces_through_the_shared_board() {
        let table = GolfTable::new(5);
        assert_eq!(table.announcement(), "Stock, 16 cards");
    }
}
