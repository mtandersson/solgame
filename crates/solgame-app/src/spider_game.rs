//! Shared Spider controller boundary. Keep the two existing backends unchanged;
//! Four Suit and Spiderette use the registered generic engine and physical instances.

use solgame_core::{
    engine::{
        self, registry,
        spider::{SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT},
        Event, Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole,
    },
    spider::{Action, MoveError, TableauCard},
};

pub use solgame_core::engine::spider::SpiderProfile;

#[derive(Debug, Clone)]
pub struct SpiderGame(Box<GenericSpider>);

/// A finished run swept off a column by the last applied action: the cards
/// as they stood on the column, and the column's faces beneath it as they were
/// just before the sweep, so a renderer can replay where they were.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClearedRun {
    pub column: usize,
    pub cards: Vec<TableauCard>,
    /// Face-up flags of the cards that stayed, bottom to top, before any turn-up.
    pub below: Vec<bool>,
}

#[derive(Debug, Clone)]
struct GenericSpider {
    cleared: Vec<ClearedRun>,
    profile: SpiderProfile,
    game: RuleGame,
    tableau: Vec<ZoneId>,
    stock: ZoneId,
    foundations: Vec<ZoneId>,
    columns: Vec<Vec<TableauCard>>,
}

impl GenericSpider {
    fn new(seed: u64, profile: SpiderProfile, id: &str) -> Self {
        let game = registry::lookup_str(id)
            .expect("generic Spider is registered")
            .start(seed)
            .expect("built-in Spider spec");
        let spec = game.spec();
        let tableau = spec.zones_of(ZoneRole::Tableau);
        let columns = vec![Vec::new(); tableau.len()];
        let stock = spec.first_of(ZoneRole::Stock).expect("Spider stock");
        let foundations = spec.zones_of(ZoneRole::Foundation);
        let mut adapter = Self {
            cleared: Vec::new(),
            profile,
            game,
            tableau,
            stock,
            foundations,
            columns,
        };
        adapter.refresh();
        adapter
    }

    fn refresh(&mut self) {
        for (column, &id) in self.columns.iter_mut().zip(&self.tableau) {
            column.clear();
            column.extend(self.game.zone(id).iter().map(|state| TableauCard {
                rank: state.card.rank,
                suit: state.card.suit,
                face_up: state.face_up,
            }));
        }
    }

    fn to_generic(&self, action: Action) -> Result<engine::Action, MoveError> {
        match action {
            Action::DealRow => Ok(engine::Action::DealRow),
            Action::Move { from, index, to } => {
                let from = *self.tableau.get(from).ok_or(MoveError::InvalidColumn)?;
                let to = *self.tableau.get(to).ok_or(MoveError::InvalidColumn)?;
                let count = self
                    .game
                    .zone(from)
                    .len()
                    .checked_sub(index)
                    .and_then(|n| u8::try_from(n).ok())
                    .filter(|&n| n != 0)
                    .ok_or(MoveError::InvalidRun)?;
                Ok(engine::Action::Move { from, to, count })
            }
        }
    }

    fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        let generic = self.to_generic(action)?;
        self.apply_engine(generic)
    }

    fn compound(&self, from: usize, index: usize, to: usize) -> Result<engine::Action, MoveError> {
        let engine::Action::Move { from, count, to } =
            self.to_generic(Action::Move { from, index, to })?
        else {
            unreachable!("column move")
        };
        Ok(engine::Action::CompoundMove { from, count, to })
    }

    fn apply_engine(&mut self, action: engine::Action) -> Result<(), MoveError> {
        let events = self.game.apply(action).map_err(|error| match error {
            IllegalMove::GameOver => MoveError::Won,
            IllegalMove::UnknownZone => MoveError::InvalidColumn,
            IllegalMove::SameZone => MoveError::SameColumn,
            IllegalMove::BlockedByEmptyZone => MoveError::EmptyColumn,
            IllegalMove::Empty if action == engine::Action::DealRow => MoveError::EmptyStock,
            IllegalMove::DoesNotFit => MoveError::RankMismatch,
            _ => MoveError::InvalidRun,
        })?;
        self.refresh();
        crate::feedback::applied(&self.game, &events);
        self.cleared = self.cleared_runs(&events);
        Ok(())
    }

    fn cleared_runs(&self, events: &[Event]) -> Vec<ClearedRun> {
        let mut runs = Vec::new();
        for event in events {
            let &Event::RunCompleted { from, to, count } = event else {
                continue;
            };
            let Some(column) = self.tableau.iter().position(|&z| z == from) else {
                continue;
            };
            let swept = self.game.zone(to);
            let Some(start) = swept.len().checked_sub(usize::from(count)) else {
                continue;
            };
            let mut below: Vec<bool> = self.game.zone(from).iter().map(|c| c.face_up).collect();
            // The card under a sweep is turned up by the rules afterwards.
            let turned = events.iter().any(|e| {
                matches!(*e, Event::CardFlipped { zone, face_up: true, index }
                    if zone == from && usize::from(index) + 1 == below.len())
            });
            if turned {
                if let Some(top) = below.last_mut() {
                    *top = false;
                }
            }
            runs.push(ClearedRun {
                column,
                cards: swept[start..]
                    .iter()
                    .map(|state| TableauCard {
                        rank: state.card.rank,
                        suit: state.card.suit,
                        face_up: true,
                    })
                    .collect(),
                below,
            });
        }
        runs
    }

    fn can_lift(&self, col: usize, index: usize) -> bool {
        let Some(&id) = self.tableau.get(col) else {
            return false;
        };
        self.game
            .zone(id)
            .len()
            .checked_sub(index)
            .is_some_and(|count| self.game.can_lift(id, count))
    }
}

impl SpiderGame {
    pub fn rules(&self) -> &RuleGame {
        &self.0.game
    }
    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, SpiderProfile::OneSuit)
    }

    pub fn with_profile(seed: u64, profile: SpiderProfile) -> Self {
        let id = match profile {
            SpiderProfile::OneSuit => SPIDER_1SUIT,
            SpiderProfile::TwoSuit => SPIDER_2SUIT,
            SpiderProfile::FourSuit => SPIDER_4SUIT,
            SpiderProfile::Spiderette => SPIDERETTE,
        };
        Self(Box::new(GenericSpider::new(seed, profile, id)))
    }

    pub fn profile(&self) -> SpiderProfile {
        self.0.profile
    }

    pub fn seed(&self) -> u64 {
        self.0.game.seed()
    }

    pub fn columns(&self) -> &[Vec<TableauCard>] {
        &self.0.columns
    }

    pub fn stock_len(&self) -> usize {
        self.0.game.zone(self.0.stock).len()
    }

    pub fn stock_rows(&self) -> usize {
        self.stock_len().div_ceil(self.columns().len())
    }

    pub fn required_runs(&self) -> usize {
        self.0.foundations.len()
    }

    pub fn completed_runs(&self) -> u8 {
        self.0
            .foundations
            .iter()
            .filter(|&&id| !self.0.game.zone(id).is_empty())
            .count() as u8
    }

    pub fn is_won(&self) -> bool {
        self.0.game.is_won()
    }

    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        self.0.apply(action)
    }

    pub fn apply_compound(
        &mut self,
        from: usize,
        index: usize,
        to: usize,
    ) -> Result<(), MoveError> {
        let action = self.0.compound(from, index, to)?;
        self.0.apply_engine(action)
    }

    pub fn can_compound_transfer(&self, from: usize, index: usize, to: usize) -> bool {
        self.0
            .compound(from, index, to)
            .is_ok_and(|action| self.0.game.can_apply(action))
    }

    pub fn can_lift_compound(&self, col: usize, index: usize) -> bool {
        let Some(&id) = self.0.tableau.get(col) else {
            return false;
        };
        self.0
            .game
            .zone(id)
            .len()
            .checked_sub(index)
            .is_some_and(|count| self.0.game.can_lift_compound(id, count))
    }

    /// Runs swept off the tableau by the last applied action, once.
    pub fn take_cleared(&mut self) -> Vec<ClearedRun> {
        std::mem::take(&mut self.0.cleared)
    }

    pub fn undo(&mut self) -> bool {
        let undone = self.0.game.undo();
        self.0.cleared.clear();
        if undone {
            self.0.refresh();
        }
        undone
    }
    pub fn redo(&mut self) -> bool {
        let redone = self.0.game.redo();
        self.0.cleared.clear();
        if redone {
            self.0.refresh();
        }
        redone
    }
    /// The engine action a legacy action stands for in the current position.
    pub fn action_for(&self, action: Action) -> Option<engine::Action> {
        self.0.to_generic(action).ok()
    }

    /// The legacy name of an engine action taken from the current position.
    pub fn legacy_for(&self, action: engine::Action) -> Option<Action> {
        match action {
            engine::Action::DealRow => Some(Action::DealRow),
            engine::Action::Move { from, count, to } => {
                let from_column = self.0.tableau.iter().position(|&z| z == from)?;
                let to_column = self.0.tableau.iter().position(|&z| z == to)?;
                Some(Action::Move {
                    from: from_column,
                    index: self.columns()[from_column]
                        .len()
                        .checked_sub(usize::from(count))?,
                    to: to_column,
                })
            }
            _ => None,
        }
    }

    pub fn can_transfer(&self, from: usize, index: usize, to: usize) -> bool {
        let action = Action::Move { from, index, to };
        self.0
            .to_generic(action)
            .is_ok_and(|a| self.0.game.can_apply(a))
    }
    pub fn is_stuck(&self) -> bool {
        self.0.game.is_stuck()
    }
    pub fn can_redo(&self) -> bool {
        self.0.game.can_redo()
    }

    /// The drag-shape check, independent of the target column.
    pub fn generic_can_lift(&self, column: usize, index: usize) -> Option<bool> {
        Some(self.0.can_lift(column, index))
    }

    #[cfg(test)]
    fn generic(&self) -> Option<&RuleGame> {
        Some(&self.0.game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resume::{Action as SavedAction, Checkpoint, Profile, Resumed};

    #[test]
    fn generic_resume_replays_and_rewinds_the_same_physical_cards() {
        let seed = 42;
        let start = SpiderGame::with_profile(seed, SpiderProfile::FourSuit);
        let mut live = start.clone();
        let mut checkpoint = Checkpoint::new(Profile::SpiderFour, seed);
        for action in [
            Action::Move {
                from: 1,
                index: 5,
                to: 3,
            },
            Action::DealRow,
            Action::Move {
                from: 3,
                index: 7,
                to: 7,
            },
        ] {
            live.apply(action).unwrap();
            checkpoint.actions.push(SavedAction::Spider(action));
        }
        let Resumed::Spider(mut resumed) = checkpoint.replay().unwrap() else {
            panic!("Spider resume");
        };
        assert_eq!(resumed.generic(), live.generic());
        while resumed.undo() {
            assert!(live.undo());
        }
        assert_eq!(resumed.generic(), start.generic());
        assert_eq!(live.generic(), start.generic());
    }
}

#[test]
fn highlighted_spider_targets_match_actual_transfers() {
    use SpiderProfile::*;
    for profile in [OneSuit, TwoSuit, FourSuit, Spiderette] {
        let game = SpiderGame::with_profile(42, profile);
        for (from, pile) in game.columns().iter().enumerate() {
            let index = pile.len() - 1;
            for to in 0..game.columns().len() {
                let action = Action::Move { from, index, to };
                assert_eq!(
                    game.can_transfer(from, index, to),
                    game.clone().apply(action).is_ok()
                );
            }
        }
    }
}
