use solgame_app::board::{BoardLayout, Zone};
use solgame_core::freecell::{Game, Move, Pile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot(pub Zone, pub usize);

pub struct FreeTable {
    pub game: Game,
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
            focus: Spot(Zone::Column(0), 6),
            selected: None,
            message: "Ready to play.",
        }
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
        if mv.is_some_and(|mv| self.game.apply(mv).is_ok()) {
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
