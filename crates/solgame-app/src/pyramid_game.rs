//! Pyramid as the app sees it: the legacy [`solgame_core::pyramid::Game`]
//! vocabulary over the shared rules engine. Rules, dealing and undo/redo come
//! from the engine; this translates names.

use macroquad::prelude::Rect;
use solgame_core::engine::{
    pyramid::PYRAMID, registry, Action as Generic, Game as _, IllegalMove, RuleGame, ZoneId,
    ZoneRole,
};
use solgame_core::pyramid::{Action, MoveError, Outcome, Position, Profile, Source, View, CELLS};
use solgame_core::Card;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyramidGame {
    rules: RuleGame,
    profile: Profile,
    stock: ZoneId,
    waste: ZoneId,
    removed: ZoneId,
    cells: Vec<ZoneId>,
}

impl PyramidGame {
    pub fn rules(&self) -> &RuleGame {
        &self.rules
    }
    pub const SHUFFLE_VERSION: u8 = 1;

    pub fn new(seed: u64, profile: Profile) -> Self {
        let rules = registry::lookup_str(PYRAMID)
            .expect("Pyramid is registered")
            .start(seed)
            .expect("Pyramid spec is valid");
        let spec = rules.spec();
        Self {
            stock: spec.first_of(ZoneRole::Stock).expect("Pyramid stock"),
            waste: spec.first_of(ZoneRole::Waste).expect("Pyramid waste"),
            removed: spec.first_of(ZoneRole::Discard).expect("Pyramid discard"),
            cells: spec.zones_of(ZoneRole::Pyramid),
            profile,
            rules,
        }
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

    pub fn view(&self) -> View {
        let mut cells: [Option<Card>; CELLS] = [None; CELLS];
        for (slot, &zone) in cells.iter_mut().zip(&self.cells) {
            *slot = self.rules.zone(zone).first().map(|c| c.card);
        }
        let waste = self.rules.zone(self.waste);
        View::new(
            cells,
            self.rules.zone(self.stock).len(),
            waste.last().map(|c| c.card),
            waste.len(),
            self.rules.zone(self.removed).len(),
        )
    }

    pub fn outcome(&self) -> Outcome {
        if self.rules.is_won() {
            Outcome::Won
        } else if self.legal_actions().is_empty() {
            Outcome::Stuck
        } else {
            Outcome::InProgress
        }
    }

    /// Every engine zone with the place it holds on the Pyramid table: the stock,
    /// the waste and the removed pile, then the 28 pyramid cells.
    pub fn zone_slots(
        &self,
        stock: Rect,
        waste: Rect,
        removed: Rect,
        cells: impl Iterator<Item = (Position, Rect)>,
    ) -> Vec<(ZoneId, Rect)> {
        let mut places = vec![(self.stock, stock), (self.waste, waste)];
        places.extend(
            cells.filter_map(|(position, rect)| Some((*self.cells.get(position.index())?, rect))),
        );
        places.push((self.removed, removed));
        places
    }

    /// The engine zone a board source stands for (for announcements).
    pub fn zone_of(&self, source: Source) -> Option<ZoneId> {
        self.zone(source)
    }

    fn zone(&self, source: Source) -> Option<ZoneId> {
        match source {
            Source::Pyramid(position) => self.cells.get(position.index()).copied(),
            Source::Waste => Some(self.waste),
        }
    }

    pub fn source(&self, zone: ZoneId) -> Option<Source> {
        if zone == self.waste {
            Some(Source::Waste)
        } else {
            let index = self.cells.iter().position(|&z| z == zone)?;
            Some(Source::Pyramid(Position::from_index(index)?))
        }
    }

    fn generic(&self, action: Action) -> Option<Generic> {
        Some(match action {
            Action::Draw => Generic::Draw,
            Action::RemoveKing(s) => Generic::Remove(self.zone(s)?),
            Action::RemovePair(a, b) => {
                // Click order must not change the engine action: its discard
                // order and saved replay follow the zone order, as in `legal_actions`.
                let (a, b) = (self.zone(a)?, self.zone(b)?);
                if a.index() <= b.index() {
                    Generic::Pair(a, b)
                } else {
                    Generic::Pair(b, a)
                }
            }
        })
    }

    fn legacy(&self, action: Generic) -> Option<Action> {
        Some(match action {
            Generic::Draw => Action::Draw,
            Generic::Remove(z) => Action::RemoveKing(self.source(z)?),
            Generic::Pair(a, b) => {
                // Legacy order lists pyramid cells first and the waste last.
                let (a, b) = if a == self.waste { (b, a) } else { (a, b) };
                Action::RemovePair(self.source(a)?, self.source(b)?)
            }
            _ => return None,
        })
    }

    /// The engine action a legacy action stands for.
    pub fn action_for(&self, action: Action) -> Option<Generic> {
        self.generic(action)
    }

    /// The legacy name of an engine action.
    pub fn legacy_for(&self, action: Generic) -> Option<Action> {
        self.legacy(action)
    }

    pub fn legal_actions(&self) -> Vec<Action> {
        self.rules
            .legal_actions()
            .into_iter()
            .filter_map(|a| self.legacy(a))
            .collect()
    }

    pub fn apply(&mut self, action: Action) -> Result<(), MoveError> {
        let generic = self.generic(action).ok_or(MoveError::Unavailable)?;
        let events = self.rules.apply(generic).map_err(|e| match e {
            IllegalMove::GameOver => MoveError::Won,
            IllegalMove::Empty | IllegalMove::NoStock | IllegalMove::NoRedeals
                if action == Action::Draw =>
            {
                MoveError::EmptyStock
            }
            IllegalMove::SameZone => MoveError::SameSource,
            IllegalMove::DoesNotFit | IllegalMove::NoRule => MoveError::NotThirteen,
            _ => MoveError::Unavailable,
        })?;
        crate::feedback::applied(&self.rules, &events);
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        self.rules.undo()
    }
    pub fn can_redo(&self) -> bool {
        self.rules.can_redo()
    }
    pub fn redo(&mut self) -> bool {
        self.rules.redo()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::pyramid::Game as Legacy;

    fn key(a: &Action) -> String {
        format!("{a:?}")
    }

    #[test]
    fn matches_the_legacy_engine_move_for_move() {
        for seed in 0..12 {
            let mut a = PyramidGame::new(seed, Profile::SinglePass);
            let mut b = Legacy::new(seed, Profile::SinglePass);
            for step in 0..200 {
                assert_eq!(a.view(), b.view(), "seed {seed} step {step}");
                assert_eq!(a.outcome(), b.outcome());
                let (mut x, mut y) = (a.legal_actions(), b.legal_actions());
                x.sort_by_key(key);
                y.sort_by_key(key);
                assert_eq!(x, y, "seed {seed} step {step}");
                let legal = b.legal_actions();
                let Some(&mv) = legal.get(step * 5 % legal.len().max(1)) else {
                    break;
                };
                a.apply(mv).unwrap();
                b.apply(mv).unwrap();
            }
            assert_eq!(a.undo(), b.undo());
            assert_eq!(a.view(), b.view());
        }
    }
}
