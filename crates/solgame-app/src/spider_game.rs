//! Shared Spider controller boundary. Keep the two existing backends unchanged;
//! Four Suit and Spiderette use the registered generic engine and physical instances.

use solgame_core::{
    engine::{
        self, registry,
        spider::{SPIDERETTE, SPIDER_4SUIT},
        Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole,
    },
    spider::{self, Action, MoveError, TableauCard},
};

pub use solgame_core::engine::spider::SpiderProfile;

#[derive(Debug, Clone)]
pub struct SpiderGame(Backend);

#[derive(Debug, Clone)]
enum Backend {
    Native(Box<spider::Game>),
    Generic(Box<GenericSpider>),
}

#[derive(Debug, Clone)]
struct GenericSpider {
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
        self.game.apply(generic).map_err(|error| match error {
            IllegalMove::GameOver => MoveError::Won,
            IllegalMove::UnknownZone => MoveError::InvalidColumn,
            IllegalMove::SameZone => MoveError::SameColumn,
            IllegalMove::BlockedByEmptyZone => MoveError::EmptyColumn,
            IllegalMove::Empty if action == Action::DealRow => MoveError::EmptyStock,
            IllegalMove::DoesNotFit => MoveError::RankMismatch,
            _ => MoveError::InvalidRun,
        })?;
        self.refresh();
        Ok(())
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
    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, SpiderProfile::OneSuit)
    }

    pub fn with_profile(seed: u64, profile: SpiderProfile) -> Self {
        Self(match profile {
            SpiderProfile::OneSuit => Backend::Native(Box::new(spider::Game::new(seed))),
            SpiderProfile::TwoSuit => Backend::Native(Box::new(spider::Game::with_profile(
                seed,
                spider::Profile::TwoSuit,
            ))),
            SpiderProfile::FourSuit => {
                Backend::Generic(Box::new(GenericSpider::new(seed, profile, SPIDER_4SUIT)))
            }
            SpiderProfile::Spiderette => {
                Backend::Generic(Box::new(GenericSpider::new(seed, profile, SPIDERETTE)))
            }
        })
    }

    pub fn profile(&self) -> SpiderProfile {
        match &self.0 {
            Backend::Native(game) => match game.profile() {
                spider::Profile::OneSuit => SpiderProfile::OneSuit,
                spider::Profile::TwoSuit => SpiderProfile::TwoSuit,
            },
            Backend::Generic(game) => game.profile,
        }
    }

    pub fn seed(&self) -> u64 {
        match &self.0 {
            Backend::Native(game) => game.seed(),
            Backend::Generic(four) => four.game.seed(),
        }
    }

    pub fn columns(&self) -> &[Vec<TableauCard>] {
        match &self.0 {
            Backend::Native(game) => game.columns(),
            Backend::Generic(four) => &four.columns,
        }
    }

    pub fn stock_len(&self) -> usize {
        match &self.0 {
            Backend::Native(game) => game.stock_len(),
            Backend::Generic(four) => four.game.zone(four.stock).len(),
        }
    }

    pub fn stock_rows(&self) -> usize {
        self.stock_len().div_ceil(self.columns().len())
    }

    pub fn required_runs(&self) -> usize {
        match &self.0 {
            Backend::Native(_) => 8,
            Backend::Generic(game) => game.foundations.len(),
        }
    }

    pub fn completed_runs(&self) -> u8 {
        match &self.0 {
            Backend::Native(game) => game.completed_runs(),
            Backend::Generic(four) => four
                .foundations
                .iter()
                .filter(|&&id| !four.game.zone(id).is_empty())
                .count() as u8,
        }
    }

    pub fn is_won(&self) -> bool {
        match &self.0 {
            Backend::Native(game) => game.is_won(),
            Backend::Generic(four) => four.game.is_won(),
        }
    }

    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        match &mut self.0 {
            Backend::Native(game) => game.apply(action),
            Backend::Generic(four) => four.apply(action),
        }
    }

    pub fn undo(&mut self) -> bool {
        match &mut self.0 {
            Backend::Native(game) => game.undo(),
            Backend::Generic(four) => {
                let undone = four.game.undo();
                if undone {
                    four.refresh();
                }
                undone
            }
        }
    }
    pub fn redo(&mut self) -> bool {
        match &mut self.0 {
            Backend::Native(game) => game.redo(),
            Backend::Generic(four) => {
                let redone = four.game.redo();
                if redone {
                    four.refresh();
                }
                redone
            }
        }
    }
    pub fn can_transfer(&self, from: usize, index: usize, to: usize) -> bool {
        let action = Action::Move { from, index, to };
        match &self.0 {
            Backend::Native(g) => g.validate(action).is_ok(),
            Backend::Generic(g) => g.to_generic(action).is_ok_and(|a| g.game.can_apply(a)),
        }
    }
    pub fn is_stuck(&self) -> bool {
        match &self.0 {
            Backend::Native(game) => game.is_stuck(),
            Backend::Generic(four) => four.game.is_stuck(),
        }
    }
    pub fn can_redo(&self) -> bool {
        match &self.0 {
            Backend::Native(game) => game.can_redo(),
            Backend::Generic(four) => four.game.can_redo(),
        }
    }

    /// The generic drag-shape check, independent of the target column.
    /// Existing Native variants keep their established UI helper.
    pub fn generic_can_lift(&self, column: usize, index: usize) -> Option<bool> {
        match &self.0 {
            Backend::Native(_) => None,
            Backend::Generic(four) => Some(four.can_lift(column, index)),
        }
    }

    #[cfg(test)]
    fn generic(&self) -> Option<&RuleGame> {
        match &self.0 {
            Backend::Native(_) => None,
            Backend::Generic(four) => Some(&four.game),
        }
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
