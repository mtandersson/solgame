//! The Klondike family as the app sees it: the legacy [`solgame_core::Game`]
//! vocabulary (slices of cards, `Move`, `Source`, `Destination`) over the shared
//! rules engine. All legality, dealing, undo and redo come from the engine; this
//! only translates names and keeps read-only slices of the position in step.

use solgame_core::engine::{
    assist, klondike as specs, registry, Action, Game as _, GameId, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{
    Card, Destination, DrawProfile, KlondikeLayout, Move, MoveError, Source, Suit, TableauCard,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Position {
    stock: usize,
    waste: Vec<Card>,
    foundations: [Vec<Card>; 4],
    tableau: Vec<Vec<TableauCard>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KlondikeGame {
    rules: RuleGame,
    layout: KlondikeLayout,
    draw: DrawProfile,
    stock: Option<ZoneId>,
    waste: Option<ZoneId>,
    foundations: Vec<ZoneId>,
    tableau: Vec<ZoneId>,
    position: Position,
}

impl KlondikeGame {
    pub const SHUFFLE_VERSION: u8 = 1;
    pub const COLUMN_COUNT: usize = 7;

    pub fn new(seed: u64) -> Self {
        Self::with_draw_profile(seed, DrawProfile::One)
    }

    pub fn with_draw_profile(seed: u64, draw: DrawProfile) -> Self {
        let id = match draw {
            DrawProfile::One => specs::KLONDIKE_DRAW1,
            DrawProfile::Three => specs::KLONDIKE_DRAW3,
        };
        Self::start(id, seed, KlondikeLayout::Classic, draw)
    }

    pub fn vegas(seed: u64, draw: DrawProfile) -> Self {
        let rules = RuleGame::new(specs::vegas(draw), seed).expect("Vegas rules are valid");
        Self::wrap(rules, KlondikeLayout::Classic, draw)
    }

    pub fn thoughtful(seed: u64) -> Self {
        Self::start(
            specs::THOUGHTFUL,
            seed,
            KlondikeLayout::Thoughtful,
            DrawProfile::Three,
        )
    }

    pub fn whitehead(seed: u64) -> Self {
        Self::start(
            specs::WHITEHEAD,
            seed,
            KlondikeLayout::Whitehead,
            DrawProfile::One,
        )
    }

    pub fn easthaven(seed: u64) -> Self {
        Self::start(
            specs::EASTHAVEN,
            seed,
            KlondikeLayout::Easthaven,
            DrawProfile::One,
        )
    }

    pub fn yukon(seed: u64) -> Self {
        Self::start(specs::YUKON, seed, KlondikeLayout::Yukon, DrawProfile::One)
    }

    pub fn russian(seed: u64) -> Self {
        Self::start(
            specs::RUSSIAN,
            seed,
            KlondikeLayout::Russian,
            DrawProfile::One,
        )
    }

    fn start(id: &str, seed: u64, layout: KlondikeLayout, draw: DrawProfile) -> Self {
        let rules = registry::lookup_str(id)
            .expect("Klondike family is registered")
            .start(seed)
            .expect("Klondike family specs are valid");
        Self::wrap(rules, layout, draw)
    }

    /// Adopt an engine game that is a member of the Klondike family.
    pub fn from_rules(rules: RuleGame) -> Option<Self> {
        let (layout, draw) = Self::family(rules.spec().id.as_str())?;
        Some(Self::wrap(rules, layout, draw))
    }

    fn family(id: &str) -> Option<(KlondikeLayout, DrawProfile)> {
        Some(match id {
            specs::KLONDIKE_DRAW1 | specs::VEGAS_DRAW1 => {
                (KlondikeLayout::Classic, DrawProfile::One)
            }
            specs::KLONDIKE_DRAW3 | specs::VEGAS_DRAW3 => {
                (KlondikeLayout::Classic, DrawProfile::Three)
            }
            specs::THOUGHTFUL => (KlondikeLayout::Thoughtful, DrawProfile::Three),
            specs::WHITEHEAD => (KlondikeLayout::Whitehead, DrawProfile::One),
            specs::EASTHAVEN => (KlondikeLayout::Easthaven, DrawProfile::One),
            specs::YUKON => (KlondikeLayout::Yukon, DrawProfile::One),
            specs::RUSSIAN => (KlondikeLayout::Russian, DrawProfile::One),
            _ => return None,
        })
    }

    fn wrap(rules: RuleGame, layout: KlondikeLayout, draw: DrawProfile) -> Self {
        let spec = rules.spec();
        let mut game = Self {
            stock: spec.first_of(ZoneRole::Stock),
            waste: spec.first_of(ZoneRole::Waste),
            foundations: spec.zones_of(ZoneRole::Foundation),
            tableau: spec.zones_of(ZoneRole::Tableau),
            layout,
            draw,
            position: Position::default(),
            rules,
        };
        game.refresh();
        game
    }

    fn refresh(&mut self) {
        let rules = &self.rules;
        let cards = |zone: Option<ZoneId>| -> Vec<Card> {
            zone.map(|z| rules.zone(z).iter().map(|c| c.card).collect())
                .unwrap_or_default()
        };
        self.position = Position {
            stock: self.stock.map_or(0, |z| rules.zone(z).len()),
            waste: cards(self.waste),
            foundations: std::array::from_fn(|i| cards(self.foundations.get(i).copied())),
            tableau: self
                .tableau
                .iter()
                .map(|&z| {
                    rules
                        .zone(z)
                        .iter()
                        .map(|c| TableauCard {
                            card: c.card,
                            face_up: c.face_up,
                        })
                        .collect()
                })
                .collect(),
        };
    }

    pub fn rules(&self) -> &RuleGame {
        &self.rules
    }

    pub fn game_id(&self) -> &GameId {
        &self.rules.spec().id
    }

    pub fn seed(&self) -> u64 {
        self.rules.seed()
    }
    pub const fn draw_profile(&self) -> DrawProfile {
        self.draw
    }
    pub const fn layout(&self) -> KlondikeLayout {
        self.layout
    }
    pub const fn is_thoughtful(&self) -> bool {
        matches!(self.layout, KlondikeLayout::Thoughtful)
    }
    pub const fn is_whitehead(&self) -> bool {
        matches!(self.layout, KlondikeLayout::Whitehead)
    }
    pub const fn is_easthaven(&self) -> bool {
        matches!(self.layout, KlondikeLayout::Easthaven)
    }
    pub const fn has_stock(&self) -> bool {
        self.layout.has_stock()
    }
    pub const fn has_waste(&self) -> bool {
        self.layout.has_stock() && !self.is_easthaven()
    }
    pub fn stock_len(&self) -> usize {
        self.position.stock
    }
    pub fn waste(&self) -> &[Card] {
        &self.position.waste
    }
    /// Waste cards shown fanned: the newest draw's cards still there (draw 3), not
    /// a sliding window over older draws.
    pub fn waste_fan(&self) -> usize {
        self.rules().waste_fan()
    }

    pub fn foundation(&self, suit: Suit) -> &[Card] {
        &self.position.foundations[suit as usize]
    }
    /// The cards in tableau column 0..7; empty outside the board.
    pub fn column(&self, col: usize) -> &[TableauCard] {
        self.position
            .tableau
            .get(col)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn move_count(&self) -> usize {
        self.rules.move_count()
    }
    pub fn is_won(&self) -> bool {
        self.rules.is_won()
    }

    /// The engine action that a legacy move stands for, if it names real piles.
    pub fn action_for(&self, mv: Move) -> Option<Action> {
        match mv {
            Move::Draw => [Action::Draw, Action::DealRow]
                .into_iter()
                .find(|&a| self.rules.can_apply(a))
                .or(Some(Action::Draw)),
            Move::Transfer { from, to } => {
                let (from_zone, count) = match from {
                    Source::Waste => (self.waste?, 1),
                    Source::Foundation(s) => (*self.foundations.get(s as usize)?, 1),
                    Source::Tableau { column, index } => (
                        *self.tableau.get(column)?,
                        self.column(column).len().checked_sub(index)?,
                    ),
                };
                let to_zone = match to {
                    Destination::Tableau(c) => *self.tableau.get(c)?,
                    Destination::Foundation(s) => *self.foundations.get(s as usize)?,
                };
                Some(Action::Move {
                    from: from_zone,
                    count: u8::try_from(count).ok().filter(|&c| c > 0)?,
                    to: to_zone,
                })
            }
        }
    }

    /// The legacy name of an engine action taken from the current position.
    pub fn move_for(&self, action: Action) -> Option<Move> {
        match action {
            Action::Draw | Action::DealRow => Some(Move::Draw),
            Action::Move { from, count, to } => {
                let source = if Some(from) == self.waste {
                    Source::Waste
                } else if let Some(i) = self.foundations.iter().position(|&z| z == from) {
                    Source::Foundation(Suit::ALL[i])
                } else {
                    let column = self.tableau.iter().position(|&z| z == from)?;
                    Source::Tableau {
                        column,
                        index: self.column(column).len().checked_sub(count as usize)?,
                    }
                };
                let destination = if let Some(i) = self.foundations.iter().position(|&z| z == to) {
                    Destination::Foundation(Suit::ALL[i])
                } else {
                    Destination::Tableau(self.tableau.iter().position(|&z| z == to)?)
                };
                Some(Move::Transfer {
                    from: source,
                    to: destination,
                })
            }
            _ => None,
        }
    }

    pub fn can_transfer_explicitly(&self, from: Source, to: Destination) -> bool {
        self.can_apply(Move::Transfer { from, to })
            || self
                .whitehead_compound(from, to)
                .is_some_and(|action| self.rules.can_apply(action))
    }

    pub fn can_apply(&self, mv: Move) -> bool {
        self.action_for(mv).is_some_and(|a| self.rules.can_apply(a))
    }

    pub fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        self.apply_with_events(mv).map(|_| ())
    }

    fn apply_with_events(&mut self, mv: Move) -> Result<solgame_core::engine::Events, MoveError> {
        let action = self.action_for(mv).ok_or(MoveError::InvalidColumn)?;
        self.apply_action_with_events(action)
    }

    pub(crate) fn apply_action_with_events(
        &mut self,
        action: Action,
    ) -> Result<solgame_core::engine::Events, MoveError> {
        use solgame_core::engine::IllegalMove as I;
        let events = self.rules.apply(action).map_err(|e| match e {
            I::Empty | I::NoStock | I::NoRedeals => MoveError::Empty,
            I::FaceDown => MoveError::FaceDown,
            I::BrokenRun => MoveError::BrokenSequence,
            I::SameZone => MoveError::SamePile,
            I::CountOutOfRange => MoveError::InvalidIndex,
            _ => MoveError::CannotBuild,
        })?;
        self.refresh();
        Ok(events)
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

    pub fn is_stuck(&self) -> bool {
        self.rules.is_stuck()
    }

    /// One exposed card to its matching foundation, if legal. Never draws.
    pub fn foundation_move(&self, from: Source) -> Option<Move> {
        let zone = match from {
            Source::Waste => self.waste?,
            Source::Tableau { column, index } => {
                let pile = self.column(column);
                if index != pile.len().checked_sub(1)? || !pile[index].face_up {
                    return None;
                }
                *self.tableau.get(column)?
            }
            Source::Foundation(_) => return None,
        };
        let action = assist::foundation_action(&self.rules, zone)?;
        self.move_for(action)
    }

    /// Conservative assistance: both cards that could use this card as a
    /// tableau parent are already home. Considers visible tops only.
    pub fn safe_foundation_move(&self) -> Option<Move> {
        let sources =
            std::iter::once(Source::Waste).chain((0..Self::COLUMN_COUNT).filter_map(|column| {
                Some(Source::Tableau {
                    column,
                    index: self.column(column).len().checked_sub(1)?,
                })
            }));
        sources
            .filter_map(|src| self.foundation_move(src))
            .find(|mv| {
                let Move::Transfer {
                    to: Destination::Foundation(suit),
                    ..
                } = *mv
                else {
                    return false;
                };
                let needed = self.foundation(suit).len();
                Suit::ALL
                    .into_iter()
                    .filter(|s| (s.is_red() == suit.is_red()) == self.is_whitehead())
                    .all(|s| self.foundation(s).len() >= needed)
            })
    }

    /// A complete foundation-only finish, never a partial hint.
    pub fn finish_plan(&self) -> Option<Vec<Move>> {
        let mut probe = self.clone();
        let mut plan = Vec::new();
        for action in assist::finish_plan(&self.rules)? {
            let mv = probe.move_for(action)?;
            probe.apply(mv).ok()?;
            plan.push(mv);
        }
        Some(plan)
    }

    /// Explicit Whitehead input can pick up a buffered transfer; quick moves stay ordinary.
    pub fn can_pick_up_whitehead(&self, column: usize, index: usize) -> bool {
        self.is_movable_run(column, index)
            || (self.is_whitehead()
                && self.tableau.get(column).is_some_and(|&zone| {
                    self.column(column)
                        .len()
                        .checked_sub(index)
                        .is_some_and(|count| self.rules.can_lift_compound(zone, count))
                }))
    }

    pub(crate) fn whitehead_compound(&self, from: Source, to: Destination) -> Option<Action> {
        if !self.is_whitehead() {
            return None;
        }
        let (Source::Tableau { column, index }, Destination::Tableau(target)) = (from, to) else {
            return None;
        };
        let count = u8::try_from(self.column(column).len().checked_sub(index)?).ok()?;
        Some(Action::CompoundMove {
            from: *self.tableau.get(column)?,
            count,
            to: *self.tableau.get(target)?,
        })
    }

    /// Whether a tableau suffix can be picked up, before considering its destination.
    pub fn is_movable_run(&self, column: usize, index: usize) -> bool {
        let Some(&zone) = self.tableau.get(column) else {
            return false;
        };
        self.column(column)
            .get(index..)
            .is_some_and(|run| !run.is_empty() && run.iter().all(|c| c.face_up))
            && self.rules.can_lift(zone, self.column(column).len() - index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::Game as Legacy;

    #[test]
    fn matches_the_legacy_engine_move_for_move() {
        type Make = (fn(u64) -> KlondikeGame, fn(u64) -> Legacy);
        let makes: [Make; 6] = [
            (KlondikeGame::new, Legacy::new),
            (KlondikeGame::thoughtful, Legacy::thoughtful),
            (KlondikeGame::whitehead, Legacy::whitehead),
            (KlondikeGame::easthaven, Legacy::easthaven),
            (KlondikeGame::yukon, Legacy::yukon),
            (KlondikeGame::russian, Legacy::russian),
        ];
        for (new, old) in makes {
            for seed in 0..6 {
                let (mut a, mut b) = (new(seed), old(seed));
                for step in 0..60 {
                    for c in 0..7 {
                        assert_eq!(a.column(c), b.column(c));
                    }
                    assert_eq!(a.waste(), b.waste());
                    assert_eq!(a.stock_len(), b.stock_len());
                    assert_eq!(a.is_stuck(), b.is_stuck());
                    assert_eq!(a.safe_foundation_move(), b.safe_foundation_move());
                    // Take the first legal move in a fixed order on both.
                    let mut moves = vec![Move::Draw];
                    for from in std::iter::once(Source::Waste)
                        .chain(Suit::ALL.map(Source::Foundation))
                        .chain((0..7).flat_map(|column| {
                            (0..b.column(column).len())
                                .map(move |index| Source::Tableau { column, index })
                        }))
                    {
                        for to in (0..7)
                            .map(Destination::Tableau)
                            .chain(Suit::ALL.map(Destination::Foundation))
                        {
                            moves.push(Move::Transfer { from, to });
                        }
                    }
                    let legal: Vec<Move> = moves.into_iter().filter(|&m| b.can_apply(m)).collect();
                    for &m in &legal {
                        assert!(a.can_apply(m), "{m:?} on seed {seed}");
                    }
                    let Some(&mv) = legal.get(step % legal.len().max(1)) else {
                        break;
                    };
                    a.apply(mv).unwrap();
                    b.apply(mv).unwrap();
                }
            }
        }
    }
}
