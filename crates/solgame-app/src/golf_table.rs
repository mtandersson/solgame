use crate::board::{BoardLayout, Zone};
pub use crate::golf_game::GolfGame as Game;
use crate::history::{AttemptId, Win};
use crate::resume::{
    Action as SavedAction, Checkpoint, HistoryProfile, Profile as SavedProfile, Timeline,
};
use macroquad::prelude::{KeyCode, Vec2};
use solgame_core::golf::{Action, MoveError, Outcome, Profile, COLUMNS};
use std::io;

pub const LAYOUT: BoardLayout = BoardLayout::KLONDIKE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Stock,
    Column(usize),
}

pub struct GolfTable {
    game: Game,
    timeline: Timeline,
    focus: Spot,
    message: &'static str,
}

impl GolfTable {
    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed, Profile::NonWrapping),
            timeline: Timeline::new(HistoryProfile::GolfNonWrapping, seed),
            focus: Spot::Stock,
            message: "Move an exposed card one rank above or below the waste.",
        }
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        if self.game.outcome() != Outcome::InProgress {
            return Err(io::Error::other("Only in-progress Golf deals can be saved"));
        }
        self.timeline.checkpoint(false)
    }

    /// Stuck is still an unwon attempt; the shared replacement observer,
    /// not the rule transition, decides whether the player abandoned it.
    pub fn progress(&self) -> crate::history::Win {
        self.timeline.progress()
    }
    pub fn set_clock_paused(&mut self, paused: bool) {
        self.timeline
            .set_clock_paused(paused || self.game.outcome() != Outcome::InProgress);
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        self.timeline
            .attempt_state(self.game.outcome() == Outcome::Won)
    }

    pub fn observe_win(&mut self) -> Option<Win> {
        self.timeline
            .observe_win(self.game.outcome() == Outcome::Won)
    }

    pub fn from_checkpoint(
        timeline: Checkpoint,
        legacy: solgame_core::golf::Game,
    ) -> io::Result<Self> {
        let mut game = Game::new(legacy.seed(), legacy.profile());
        for action in &timeline.actions {
            let SavedAction::Golf(action) = *action else {
                return Err(io::Error::other("Illegal resume action"));
            };
            game.apply(action)
                .map_err(|_| io::Error::other("Illegal resume action"))?;
        }
        if timeline.profile != SavedProfile::GolfNonWrapping
            || timeline.seed != game.seed()
            || timeline.shuffle_version != Game::SHUFFLE_VERSION
            || timeline.actions.len() != game.move_count()
            || game.outcome() != Outcome::InProgress
        {
            return Err(io::Error::other(
                "Checkpoint does not match an in-progress Golf deal",
            ));
        }
        Ok(Self {
            game,
            timeline: Timeline::from_checkpoint(HistoryProfile::GolfNonWrapping, timeline)?,
            focus: Spot::Stock,
            message: "Saved deal resumed.",
        })
    }

    pub const fn game(&self) -> &Game {
        &self.game
    }

    pub const fn focus(&self) -> Spot {
        self.focus
    }

    pub fn is_stuck(&self) -> bool {
        self.game.outcome() == Outcome::Stuck
    }
    pub fn status(&self) -> &'static str {
        match self.game.outcome() {
            Outcome::Won => "You won! Every column is clear.",
            Outcome::Stuck => "No legal moves left. Undo, replay, or start a new deal.",
            Outcome::InProgress => self.message,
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
        self.focus = spot;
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
        self.message = match &result {
            Ok(()) => {
                self.timeline.applied(SavedAction::Golf(action));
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
            self.activate(self.focus);
        } else if pressed(Tab) || pressed(Left) || pressed(Right) {
            let at = match self.focus {
                Spot::Stock => 0,
                Spot::Column(column) => column + 1,
            };
            let next = if pressed(Left) || (pressed(Tab) && shift) {
                (at + COLUMNS) % (COLUMNS + 1)
            } else {
                (at + 1) % (COLUMNS + 1)
            };
            self.focus = if next == 0 {
                Spot::Stock
            } else {
                Spot::Column(next - 1)
            };
        } else {
            return false;
        }
        true
    }

    pub fn undo(&mut self) {
        self.message = if self.game.undo() {
            self.timeline.undone();
            "Move undone."
        } else {
            "Nothing to undo."
        };
    }
    pub fn redo(&mut self) {
        self.message = if self.game.redo() {
            self.timeline.redone();
            "Move redone."
        } else {
            "Nothing to redo."
        };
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

    #[test]
    fn seeded_winning_fixture_runs_through_mouse_and_keyboard_and_rewinds() {
        let mut table = GolfTable::new(0);
        let initial = table.game.clone();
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
