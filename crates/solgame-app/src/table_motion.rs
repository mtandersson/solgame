//! What a shared-table board change asks the desktop to animate beyond the
//! card glides: stock rows dealt one card at a time, and completed runs that
//! leave a board which only counts them.

use solgame_core::engine::{Event, RuleGame, ZoneId, ZoneRole};
use solgame_core::Card;

/// One completed run as it left its column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SweptRun {
    pub from: ZoneId,
    /// The run, bottom to top.
    pub cards: Vec<Card>,
    /// Face flags of the cards under the run before the sweep.
    pub below: Vec<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableMotion {
    /// Undo: forget any animation still in flight.
    Reverted,
    /// One card landed on every column from the stock.
    StockRow,
    Swept(SweptRun),
}

/// The runs `events` swept off the tableau, read from the board they left.
pub fn swept_runs(game: &RuleGame, events: &[Event]) -> Vec<SweptRun> {
    events
        .iter()
        .filter_map(|event| {
            let &Event::RunCompleted { from, to, count } = event else {
                return None;
            };
            if game.spec().zones[from.index()].role != ZoneRole::Tableau {
                return None;
            }
            let swept = game.zone(to);
            let start = swept.len().checked_sub(usize::from(count))?;
            let mut below: Vec<bool> = game.zone(from).iter().map(|c| c.face_up).collect();
            // The rules turn up the card under a sweep afterwards.
            let turned = events.iter().any(|event| {
                matches!(*event, Event::CardFlipped { zone, face_up: true, index }
                    if zone == from && usize::from(index) + 1 == below.len())
            });
            if turned {
                *below.last_mut()? = false;
            }
            Some(SweptRun {
                from,
                cards: swept[start..].iter().map(|state| state.card).collect(),
                below,
            })
        })
        .collect()
}

/// The stock and column sizes, to recognise a full row arriving.
pub struct StockShape {
    stock: usize,
    columns: Vec<usize>,
}

impl StockShape {
    pub fn of(game: &RuleGame) -> Self {
        let spec = game.spec();
        Self {
            stock: spec
                .first_of(ZoneRole::Stock)
                .map_or(0, |zone| game.zone(zone).len()),
            columns: spec
                .zones_of(ZoneRole::Tableau)
                .into_iter()
                .map(|zone| game.zone(zone).len())
                .collect(),
        }
    }

    /// Every column gained exactly one card from the stock. A short last row
    /// and a row swept away at once have no one-card-per-column animation.
    pub fn dealt_a_row_to(&self, next: &Self) -> bool {
        self.stock.checked_sub(self.columns.len()) == Some(next.stock)
            && self.columns.len() == next.columns.len()
            && self
                .columns
                .iter()
                .zip(&next.columns)
                .all(|(&before, &after)| before + 1 == after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::{registry, Action, Game as _};
    use std::sync::Arc;

    /// Spiderette collecting two cards at a time, so a sweep is one move away.
    fn short_runs(seed: u64) -> RuleGame {
        let entry = registry::lookup_str("spiderette").unwrap();
        let mut spec = entry.start(0).unwrap().spec().clone();
        spec.collect.as_mut().unwrap().len = 2;
        RuleGame::new(Arc::new(spec), seed).unwrap()
    }

    #[test]
    fn a_swept_run_reports_its_cards_and_the_column_as_it_was() {
        for seed in 0..500 {
            let mut game = short_runs(seed);
            for action in game.legal_actions() {
                let mut next = game.clone();
                let events = next.apply(action).unwrap();
                let Action::Move { to, .. } = action else {
                    continue;
                };
                let Some(run) = swept_runs(&next, &events).pop() else {
                    continue;
                };
                assert_eq!(run.from, to);
                assert_eq!(run.cards.len(), 2);
                let before: Vec<bool> = game.zone(to).iter().map(|c| c.face_up).collect();
                // The arriving card completed the run on top of one that stayed below it.
                assert_eq!(run.below, before[..before.len() - 1]);
                return;
            }
            game.undo();
        }
        panic!("no seed offers a two-card run");
    }

    #[test]
    fn only_a_full_row_from_the_stock_counts_as_dealt() {
        let mut game = short_runs(1);
        let before = StockShape::of(&game);
        assert!(!before.dealt_a_row_to(&StockShape::of(&game)));
        let events = game.apply(Action::DealRow).unwrap();
        let swept = !swept_runs(&game, &events).is_empty();
        assert_eq!(before.dealt_a_row_to(&StockShape::of(&game)), !swept);
    }
}
