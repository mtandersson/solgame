//! Golf as the app sees it: the legacy [`solgame_core::golf::Game`] vocabulary
//! over the shared rules engine. Rules, dealing and undo/redo come from the
//! engine; this translates names and keeps read-only slices of the position.

use solgame_core::engine::{
    golf::GOLF_NON_WRAPPING, registry, Action as Generic, Game as _, IllegalMove, RuleGame, ZoneId,
    ZoneRole,
};
use solgame_core::golf::{Action, MoveError, Outcome, Profile, View, COLUMNS};
use solgame_core::Card;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GolfGame {
    rules: RuleGame,
    profile: Profile,
    stock: ZoneId,
    waste: ZoneId,
    tableau: Vec<ZoneId>,
    columns: [Vec<Card>; COLUMNS],
    waste_top: Card,
}

impl GolfGame {
    pub const SHUFFLE_VERSION: u8 = 1;

    pub fn new(seed: u64, profile: Profile) -> Self {
        let rules = registry::lookup_str(GOLF_NON_WRAPPING)
            .expect("Golf is registered")
            .start(seed)
            .expect("Golf spec is valid");
        let spec = rules.spec();
        let mut game = Self {
            stock: spec.first_of(ZoneRole::Stock).expect("Golf stock"),
            waste: spec.first_of(ZoneRole::Waste).expect("Golf waste"),
            tableau: spec.zones_of(ZoneRole::Tableau),
            columns: Default::default(),
            waste_top: Card {
                suit: solgame_core::Suit::Clubs,
                rank: solgame_core::Rank::Ace,
            },
            profile,
            rules,
        };
        game.refresh();
        game
    }

    fn refresh(&mut self) {
        for (column, &zone) in self.columns.iter_mut().zip(&self.tableau) {
            column.clear();
            column.extend(self.rules.zone(zone).iter().map(|c| c.card));
        }
        self.waste_top = self
            .rules
            .zone(self.waste)
            .last()
            .expect("waste never empties")
            .card;
    }

    pub fn rules(&self) -> &RuleGame {
        &self.rules
    }

    pub fn seed(&self) -> u64 {
        self.rules.seed()
    }
    pub const fn profile(&self) -> Profile {
        self.profile
    }
    pub fn move_count(&self) -> usize {
        self.rules.move_count()
    }

    pub fn view(&self) -> View<'_> {
        View {
            columns: &self.columns,
            stock_count: self.rules.zone(self.stock).len(),
            waste_top: self.waste_top,
            waste_count: self.rules.zone(self.waste).len(),
        }
    }

    pub fn outcome(&self) -> Outcome {
        if self.rules.is_won() {
            Outcome::Won
        } else if self.rules.is_stuck() {
            Outcome::Stuck
        } else {
            Outcome::InProgress
        }
    }

    fn generic(&self, action: Action) -> Result<Generic, MoveError> {
        match action {
            Action::Draw => Ok(Generic::Draw),
            Action::Play { column } => Ok(Generic::Move {
                from: *self.tableau.get(column).ok_or(MoveError::InvalidColumn)?,
                count: 1,
                to: self.waste,
            }),
        }
    }

    /// The engine action a legacy action stands for.
    pub fn action_for(&self, action: Action) -> Option<Generic> {
        self.generic(action).ok()
    }

    /// The legacy name of an engine action.
    pub fn legacy_for(&self, action: Generic) -> Option<Action> {
        match action {
            Generic::Draw => Some(Action::Draw),
            Generic::Move { from, count: 1, to } if to == self.waste => Some(Action::Play {
                column: self.tableau.iter().position(|&z| z == from)?,
            }),
            _ => None,
        }
    }

    pub fn legal_actions(&self) -> Vec<Action> {
        (0..COLUMNS)
            .map(|column| Action::Play { column })
            .chain(std::iter::once(Action::Draw))
            .filter(|&a| self.generic(a).is_ok_and(|g| self.rules.can_apply(g)))
            .collect()
    }

    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        let generic = self.generic(action)?;
        let events = self.rules.apply(generic).map_err(|e| match e {
            IllegalMove::GameOver => MoveError::Won,
            IllegalMove::Empty if action == Action::Draw => MoveError::EmptyStock,
            IllegalMove::NoStock | IllegalMove::NoRedeals => MoveError::EmptyStock,
            IllegalMove::Empty => MoveError::EmptyColumn,
            IllegalMove::UnknownZone => MoveError::InvalidColumn,
            _ => MoveError::NotAdjacent,
        })?;
        crate::feedback::applied(&self.rules, &events);
        self.refresh();
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let done = self.rules.undo();
        self.refresh();
        done
    }
    pub fn can_redo(&self) -> bool {
        self.rules.can_redo()
    }
    pub fn redo(&mut self) -> bool {
        let done = self.rules.redo();
        self.refresh();
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::golf::Game as Legacy;

    #[test]
    fn matches_the_legacy_engine_move_for_move() {
        for seed in 0..30 {
            let mut a = GolfGame::new(seed, Profile::NonWrapping);
            let mut b = Legacy::new(seed, Profile::NonWrapping);
            for step in 0.. {
                assert_eq!(a.view(), b.view());
                assert_eq!(a.outcome(), b.outcome());
                assert_eq!(a.legal_actions(), b.legal_actions());
                let legal = b.legal_actions();
                let Some(&mv) = legal.get(step % legal.len().max(1)) else {
                    break;
                };
                a.apply(mv).unwrap();
                b.apply(mv).unwrap();
            }
            assert!(a.undo() && b.undo());
            assert_eq!(a.view(), b.view());
            assert!(a.can_redo() && a.redo());
        }
    }
}
