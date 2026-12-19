use solgame_app::board::{BoardLayout, Zone};
use solgame_app::history::{AttemptId, Win};
use solgame_app::resume::{Action as SavedAction, Checkpoint, HistoryProfile, Profile, Timeline};
use solgame_core::freecell::{Game, Move, Pile};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot(pub Zone, pub usize);

pub struct FreeTable {
    pub game: Game,
    timeline: Timeline,
    pub focus: Spot,
    pub selected: Option<Spot>,
    pub message: &'static str,
}

fn pile(zone: Zone) -> Option<Pile> {
    match zone {
        Zone::Cell(i) => Some(Pile::Cell(i)),
        Zone::Column(i) => Some(Pile::Column(i)),
        Zone::Foundation(suit) => Some(Pile::Foundation(suit)),
        Zone::Stock | Zone::Waste => None,
    }
}

impl FreeTable {
    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed),
            timeline: Timeline::new(HistoryProfile::FreeCell, seed),
            focus: Spot(Zone::Column(0), 6),
            selected: None,
            message: "Ready to play.",
        }
    }

    pub fn attempt_state(&self) -> (AttemptId, Option<Win>) {
        self.timeline.attempt_state(self.game.is_won())
    }

    pub fn observe_win(&mut self) -> Option<Win> {
        self.timeline.observe_win(self.game.is_won())
    }

    pub fn checkpoint(&self) -> io::Result<Checkpoint> {
        self.timeline.checkpoint(self.game.is_won())
    }

    pub fn from_checkpoint(checkpoint: Checkpoint, game: Game) -> io::Result<Self> {
        if checkpoint.profile != Profile::FreeCell || checkpoint.seed != game.seed() {
            return Err(io::Error::other(
                "Checkpoint does not match the resumed game",
            ));
        }
        if game.is_won() {
            return Err(io::Error::other("Only unfinished attempts can be resumed"));
        }
        let mut table = Self::new(game.seed());
        table.game = game;
        table.timeline = Timeline::from_checkpoint(HistoryProfile::FreeCell, checkpoint)?;
        table.message = "Saved deal resumed.";
        table.depth(0);
        Ok(table)
    }

    pub fn step(&mut self, step: isize) {
        let zones: Vec<_> = BoardLayout::FREECELL
            .top_zones()
            .iter()
            .copied()
            .chain((0..self.game.columns().len()).map(Zone::Column))
            .collect();
        let at = zones
            .iter()
            .position(|&zone| zone == self.focus.0)
            .unwrap_or(0);
        let zone = zones[(at as isize + step).rem_euclid(zones.len() as isize) as usize];
        let index = if let Zone::Column(col) = zone {
            self.game.columns()[col].len().saturating_sub(1)
        } else {
            0
        };
        self.focus = Spot(zone, index);
    }

    pub fn depth(&mut self, delta: isize) {
        if let Zone::Column(col) = self.focus.0 {
            self.focus.1 = self
                .focus
                .1
                .saturating_add_signed(delta)
                .min(self.game.columns()[col].len().saturating_sub(1));
        }
    }

    pub fn cancel(&mut self) {
        self.selected = None;
    }
    pub fn undo(&mut self) {
        self.cancel();
        if self.game.undo() {
            self.timeline.undone();
            self.depth(0);
            self.message = "Move undone.";
        }
    }

    fn count(&self, Spot(zone, index): Spot) -> Option<usize> {
        match zone {
            Zone::Column(col) => self
                .game
                .columns()
                .get(col)?
                .len()
                .checked_sub(index)
                .filter(|&n| n > 0),
            Zone::Cell(i) => self.game.cells().get(i)?.map(|_| 1),
            _ => None,
        }
    }

    pub fn activate(&mut self, spot: Spot) {
        self.focus = spot;
        match self.selected {
            Some(source) if source.0 != spot.0 => {
                self.transfer(source, spot);
            }
            Some(source) if source == spot => {
                self.cancel();
            }
            _ => {
                self.selected = self.count(spot).map(|_| spot);
                if self.selected.is_some() {
                    self.message = "Choose a destination.";
                }
            }
        }
    }

    pub fn transfer(&mut self, source: Spot, target: Spot) {
        let mv = self
            .count(source)
            .zip(pile(source.0))
            .zip(pile(target.0))
            .map(|((count, from), to)| Move { from, to, count });
        if let Some(mv) = mv.filter(|&mv| self.game.apply(mv).is_ok()) {
            self.timeline.applied(SavedAction::FreeCell(mv));
            self.selected = None;
            self.focus = target;
            if let Zone::Column(col) = target.0 {
                self.focus.1 = self.game.columns()[col].len().saturating_sub(1);
            }
            self.message = "Moved.";
        } else {
            self.message = "That move is not legal.";
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_restores_applied_moves_and_undo() -> io::Result<()> {
        use solgame_app::resume::{Resumed, Store};

        let mut table = FreeTable::new(42);
        let origin = table.focus;
        table.transfer(origin, Spot(Zone::Cell(0), 0));
        let other = Spot(Zone::Column(1), table.game.columns()[1].len() - 1);
        table.transfer(other, Spot(Zone::Cell(1), 0));
        table.undo();
        table.transfer(other, Spot(Zone::Cell(0), 0)); // occupied; not added
        let checkpoint = table.checkpoint()?;
        assert_eq!(checkpoint.profile, Profile::FreeCell);
        assert_eq!(checkpoint.actions.len(), 1);
        let path = std::env::temp_dir().join(format!(
            "solgame-checkpoint-freecell-{}-{:?}",
            std::process::id(),
            checkpoint.attempt
        ));
        let store = Store::new(path.clone());
        store.save(&checkpoint)?;
        let (stored, Resumed::FreeCell(game)) = store.load()?.unwrap() else {
            panic!("wrong engine")
        };
        let mut restored = FreeTable::from_checkpoint(stored, game)?;
        assert_eq!(restored.checkpoint()?.attempt, checkpoint.attempt);
        assert!(restored.checkpoint()?.elapsed_ms >= checkpoint.elapsed_ms);
        assert_eq!(restored.game, table.game);
        restored.undo();
        assert_eq!(restored.game, Game::new(42));
        assert!(restored.checkpoint()?.actions.is_empty());
        std::fs::remove_file(path)
    }

    #[test]
    fn click_transfer_and_undo_restore_the_deal() {
        let mut table = FreeTable::new(42);
        let start = table.game.clone();
        let source = table.focus;
        let cell = Spot(Zone::Cell(0), 0);
        table.activate(source);
        table.activate(cell);
        assert!(table.game.cells()[0].is_some());
        assert_eq!(table.focus, cell);
        table.undo();
        assert_eq!(table.game, start);
    }

    #[test]
    fn focus_navigates_cells_columns_and_a_sequence() {
        let mut table = FreeTable::new(42);
        table.depth(-1);
        assert_eq!(table.focus, Spot(Zone::Column(0), 5));
        table.step(-1);
        assert!(matches!(table.focus.0, Zone::Foundation(_)));
        table.step(1);
        assert_eq!(table.focus, Spot(Zone::Column(0), 6));
    }
}
