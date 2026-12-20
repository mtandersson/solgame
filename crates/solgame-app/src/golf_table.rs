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
        *self = Self::new(self.game.seed());
    }

    pub fn new_deal(&mut self) {
        *self = Self::new(self.game.seed().wrapping_add(1));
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
}
