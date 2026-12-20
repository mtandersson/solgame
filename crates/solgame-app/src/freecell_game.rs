//! The FreeCell family as the app sees it: the legacy
//! [`solgame_core::freecell::Game`] vocabulary over the shared rules engine.
//! Legality, dealing and undo/redo come from the engine; this translates names
//! and keeps read-only slices of the position in step. The one difference from
//! the legacy rules is that the pointless cell-to-cell move is not offered.

use solgame_core::engine::{
    freecell as specs, registry, Action, Game as _, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::freecell::{IllegalMove, Move, Pile, Profile};
use solgame_core::{Card, Suit};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Position {
    columns: Vec<Vec<Card>>,
    cells: Vec<Option<Card>>,
    foundations: [Vec<Card>; 4],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreecellGame {
    rules: RuleGame,
    profile: Profile,
    cells: Vec<ZoneId>,
    foundations: Vec<ZoneId>,
    columns: Vec<ZoneId>,
    position: Position,
}

impl FreecellGame {
    pub const SHUFFLE_VERSION: u8 = 1;

    pub fn new(seed: u64) -> Self {
        Self::with_profile(seed, Profile::Classic)
    }

    pub fn with_profile(seed: u64, profile: Profile) -> Self {
        let id = match profile {
            Profile::Classic => specs::FREECELL,
            Profile::Bakers => specs::BAKERS,
            Profile::EightOff => specs::EIGHT_OFF,
            Profile::Seahaven => specs::SEAHAVEN,
        };
        let rules = registry::lookup_str(id)
            .expect("FreeCell family is registered")
            .start(seed)
            .expect("FreeCell family specs are valid");
        let spec = rules.spec();
        let mut game = Self {
            cells: spec.zones_of(ZoneRole::Cell),
            foundations: spec.zones_of(ZoneRole::Foundation),
            columns: spec.zones_of(ZoneRole::Tableau),
            profile,
            position: Position::default(),
            rules,
        };
        game.refresh();
        game
    }

    fn refresh(&mut self) {
        let rules = &self.rules;
        let cards = |z: ZoneId| -> Vec<Card> { rules.zone(z).iter().map(|c| c.card).collect() };
        self.position = Position {
            columns: self.columns.iter().map(|&z| cards(z)).collect(),
            cells: self
                .cells
                .iter()
                .map(|&z| rules.zone(z).first().map(|c| c.card))
                .collect(),
            foundations: std::array::from_fn(|i| cards(self.foundations[i])),
        };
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
    pub fn columns(&self) -> &[Vec<Card>] {
        &self.position.columns
    }
    pub fn cells(&self) -> &[Option<Card>] {
        &self.position.cells
    }
    pub fn foundation(&self, suit: Suit) -> &[Card] {
        &self.position.foundations[suit as usize]
    }
    pub fn is_won(&self) -> bool {
        self.rules.is_won()
    }

    pub fn is_ordered_run(&self, cards: &[Card]) -> bool {
        !cards.is_empty()
            && cards
                .windows(2)
                .all(|pair| self.profile.tableau_link().holds(pair[1], pair[0]))
    }

    pub fn sequence_capacity(&self, target_column: usize) -> Option<usize> {
        self.columns().get(target_column)?;
        if !self.profile.can_move_runs() {
            return Some(1);
        }
        let empty_cells = self.cells().iter().filter(|c| c.is_none()).count();
        let spare = self
            .columns()
            .iter()
            .enumerate()
            .filter(|(i, c)| *i != target_column && c.is_empty())
            .count();
        Some((empty_cells + 1) << spare)
    }

    fn zone(&self, pile: Pile) -> Option<ZoneId> {
        match pile {
            Pile::Column(i) => self.columns.get(i),
            Pile::Cell(i) => self.cells.get(i),
            Pile::Foundation(s) => self.foundations.get(s as usize),
        }
        .copied()
    }

    fn pile(&self, zone: ZoneId) -> Option<Pile> {
        if let Some(i) = self.columns.iter().position(|&z| z == zone) {
            Some(Pile::Column(i))
        } else if let Some(i) = self.cells.iter().position(|&z| z == zone) {
            Some(Pile::Cell(i))
        } else {
            self.foundations
                .iter()
                .position(|&z| z == zone)
                .map(|i| Pile::Foundation(Suit::ALL[i]))
        }
    }

    pub fn action_for(&self, mv: Move) -> Option<Action> {
        Some(Action::Move {
            from: self.zone(mv.from)?,
            count: u8::try_from(mv.count).ok().filter(|&c| c > 0)?,
            to: self.zone(mv.to)?,
        })
    }

    pub fn move_for(&self, action: Action) -> Option<Move> {
        let Action::Move { from, count, to } = action else {
            return None;
        };
        Some(Move {
            from: self.pile(from)?,
            to: self.pile(to)?,
            count: usize::from(count),
        })
    }

    pub fn can_apply(&self, mv: Move) -> bool {
        mv.from != mv.to
            && !matches!((mv.from, mv.to), (Pile::Cell(_), Pile::Cell(_)))
            && self.action_for(mv).is_some_and(|a| self.rules.can_apply(a))
    }

    pub fn apply(&mut self, mv: Move) -> Result<(), IllegalMove> {
        let action = self.action_for(mv).ok_or(IllegalMove)?;
        let events = self.rules.apply(action).map_err(|_| IllegalMove)?;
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

    pub fn foundation_move(&self, from: Pile) -> Option<Move> {
        let card = match from {
            Pile::Column(column) => self.columns().get(column)?.last()?,
            Pile::Cell(cell) => self.cells().get(cell)?.as_ref()?,
            Pile::Foundation(_) => return None,
        };
        let mv = Move {
            from,
            to: Pile::Foundation(card.suit),
            count: 1,
        };
        self.can_apply(mv).then_some(mv)
    }

    pub fn safe_foundation_move(&self) -> Option<Move> {
        (0..self.cells().len())
            .map(Pile::Cell)
            .chain((0..self.columns().len()).map(Pile::Column))
            .filter_map(|from| self.foundation_move(from))
            .find(|mv| {
                let Pile::Foundation(suit) = mv.to else {
                    return false;
                };
                if self.profile != Profile::Classic {
                    return true;
                }
                let needed = self.foundation(suit).len();
                Suit::ALL
                    .into_iter()
                    .filter(|s| s.is_red() != suit.is_red())
                    .all(|s| self.foundation(s).len() >= needed)
            })
    }

    pub fn legal_actions(&self) -> impl Iterator<Item = Move> + '_ {
        use solgame_core::engine::Game as _;
        self.rules
            .legal_actions()
            .into_iter()
            .filter_map(|a| self.move_for(a))
            .filter(|&m| self.can_apply(m))
    }
    pub fn has_legal_move(&self) -> bool {
        self.legal_actions().next().is_some()
    }
    pub fn is_stuck(&self) -> bool {
        !self.is_won() && !self.has_legal_move()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::freecell::Game as Legacy;

    #[test]
    fn matches_the_legacy_engine_move_for_move() {
        for profile in [
            Profile::Classic,
            Profile::Bakers,
            Profile::EightOff,
            Profile::Seahaven,
        ] {
            for seed in 0..5 {
                let mut a = FreecellGame::with_profile(seed, profile);
                let mut b = Legacy::with_profile(seed, profile);
                for step in 0..80 {
                    assert_eq!(a.columns(), b.columns());
                    assert_eq!(a.cells(), b.cells());
                    assert_eq!(a.safe_foundation_move(), b.safe_foundation_move());
                    for c in 0..a.columns().len() {
                        assert_eq!(a.sequence_capacity(c), b.sequence_capacity(c));
                    }
                    let legal: Vec<Move> = b
                        .legal_actions()
                        .filter(|m| !matches!((m.from, m.to), (Pile::Cell(_), Pile::Cell(_))))
                        .collect();
                    let mut mine: Vec<Move> = a.legal_actions().collect();
                    let key = |m: &Move| format!("{m:?}");
                    mine.sort_by_key(key);
                    let mut theirs = legal.clone();
                    theirs.sort_by_key(key);
                    assert_eq!(mine, theirs, "{profile:?} seed {seed} step {step}");
                    let Some(&mv) = legal.get(step * 7 % legal.len().max(1)) else {
                        break;
                    };
                    a.apply(mv).unwrap();
                    b.apply(mv).unwrap();
                }
            }
        }
    }
}
