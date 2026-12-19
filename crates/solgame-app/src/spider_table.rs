use solgame_app::board::Zone;
use solgame_core::spider::{Action, Game, COLUMN_COUNT};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Spot(pub Zone, pub usize);

pub struct SpiderTable {
    pub game: Game,
    pub focus: Spot,
    pub selected: Option<Spot>,
    pub message: &'static str,
}

impl SpiderTable {
    pub fn new(seed: u64) -> Self {
        Self {
            game: Game::new(seed),
            focus: Spot(Zone::Stock, 0),
            selected: None,
            message: "Move descending runs. Fill every column before dealing a stock row.",
        }
    }
    pub fn cancel(&mut self) {
        self.selected = None;
    }
    pub fn undo(&mut self) {
        self.message = if self.game.undo() {
            "Move undone."
        } else {
            "Nothing to undo."
        };
        self.cancel();
        self.focus = Spot(Zone::Stock, 0);
    }
    fn top(&self, col: usize) -> usize {
        self.game.columns()[col].len().saturating_sub(1)
    }
    pub fn step(&mut self, step: i32) {
        let n = match self.focus.0 {
            Zone::Column(col) => col + 1,
            _ => 0,
        };
        let next = (n as i32 + step).rem_euclid((COLUMN_COUNT + 1) as i32) as usize;
        self.focus = if next == 0 {
            Spot(Zone::Stock, 0)
        } else {
            Spot(Zone::Column(next - 1), self.top(next - 1))
        };
    }
    pub fn depth(&mut self, direction: i32) {
        if let Zone::Column(col) = self.focus.0 {
            let cards = &self.game.columns()[col];
            let first = cards.iter().position(|v| v.face_up).unwrap_or(0);
            self.focus.1 = (self.focus.1 as i32 + direction)
                .clamp(first as i32, self.top(col) as i32) as usize;
        }
    }
    fn apply(&mut self, action: Action, target: Spot) {
        let old_runs = self.game.completed_runs();
        match self.game.apply(action) {
            Ok(()) => {
                self.selected = None;
                self.focus = match target.0 {
                    Zone::Column(col) => Spot(target.0, self.top(col)),
                    _ => target,
                };
                self.message = if self.game.completed_runs() > old_runs {
                    "Run completed!"
                } else if action == Action::DealRow {
                    "Stock row dealt."
                } else {
                    "Run moved."
                };
            }
            Err(solgame_core::spider::MoveError::EmptyColumn) => {
                self.message = "Fill every column before dealing a stock row."
            }
            Err(solgame_core::spider::MoveError::EmptyStock) => {
                self.message = "The stock is empty."
            }
            Err(_) => self.message = "That move is not legal.",
        }
    }
    pub fn transfer(&mut self, source: Spot, target: Spot) {
        if let (Zone::Column(from), Zone::Column(to)) = (source.0, target.0) {
            self.apply(
                Action::Move {
                    from,
                    index: source.1,
                    to,
                },
                target,
            );
        }
    }
    pub fn activate(&mut self, spot: Spot) {
        if self.game.is_won() {
            return;
        }
        if spot.0 == Zone::Stock {
            self.apply(Action::DealRow, spot);
        } else if let Some(source) = self.selected.filter(|source| source.0 != spot.0) {
            self.transfer(source, spot);
        } else if self.selected == Some(spot) {
            self.cancel();
        } else if let Zone::Column(col) = spot.0 {
            if self.game.columns()[col]
                .get(spot.1)
                .is_some_and(|card| card.face_up)
            {
                self.focus = spot;
                self.selected = Some(spot);
                self.message = "Choose a destination.";
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stock_keyboard_focus_deal_and_undo() {
        let mut table = SpiderTable::new(8);
        table.step(-1);
        assert!(table.focus.0 == Zone::Column(9));
        table.step(1);
        assert!(table.focus.0 == Zone::Stock);
        table.activate(table.focus);
        assert_eq!(table.game.stock_len(), 40);
        table.undo();
        assert_eq!(table.game.stock_len(), 50);
    }
}
