//! Tables whose foundations come in several kinds, such as half of them going up
//! and half going down.

use std::sync::Arc;

use super::builders::{home, link, one, stock_game};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Card, Rank, Suit};

use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

/// Every second rank, going round after the King.
pub(super) const BY_TWO: RankStep = RankStep::Advance(RankAdvance::Two);
/// Nothing lies on another card, but any card may go to an empty pile.
pub(super) const GAPS_ONLY: Link = Link::ANY.step(RankStep::Never);

/// Foundations that start and build alike: `per_suit` for each suit in turn.
pub(super) struct Kind {
    pub(super) first: Rank,
    pub(super) step: RankStep,
    /// How many cards each of them takes.
    pub(super) cards: u8,
    pub(super) suits: Vec<Suit>,
    /// Whether the first cards are dealt there.
    pub(super) dealt: bool,
}

pub(super) fn kind(per_suit: usize, first: Rank, step: RankStep, cards: u8) -> Kind {
    Kind {
        first,
        step,
        cards,
        suits: Suit::ALL.repeat(per_suit),
        dealt: true,
    }
}

impl Kind {
    pub(super) fn empty(mut self) -> Self {
        self.dealt = false;
        self
    }

    pub(super) fn only(mut self, suits: [Suit; 2]) -> Self {
        self.suits = suits.to_vec();
        self
    }
}

/// Half the homes up from the Ace, half down from the King, one of each per suit.
pub(super) fn up_and_down() -> [Kind; 2] {
    [
        kind(1, Rank::Ace, RankStep::Ascending, 13),
        kind(1, Rank::King, RankStep::Descending, 13),
    ]
}

/// Where the cards that are not on the table wait.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Supply {
    /// Everything is dealt at the start.
    None,
    /// One card at a time to a waste that can be turned over this many times.
    Waste(u8),
    /// A row onto the columns.
    Rows,
}

/// The foundations and the supply. Columns, reserves and `finished` follow.
pub(super) fn table(
    identity: BuiltinIdentity,
    decks: u8,
    supply: Supply,
    kinds: impl IntoIterator<Item = Kind>,
) -> GameSpec {
    let redeals = match supply {
        Supply::Waste(redeals) => redeals,
        _ => 0,
    };
    let mut spec = stock_game(identity, decks, redeals);
    match supply {
        Supply::None => spec.zones.clear(),
        Supply::Waste(_) => {}
        Supply::Rows => spec.zones.truncate(1),
    }
    if !matches!(supply, Supply::Waste(_)) {
        spec.stock = None;
    }
    if supply == Supply::Rows {
        spec.deal_row = Some(DealRowRule::to(Tableau));
    }
    replace_homes(&mut spec, kinds);
    spec
}

/// Give the game these foundations in suit, dealing the first cards of some.
pub(super) fn replace_homes(spec: &mut GameSpec, kinds: impl IntoIterator<Item = Kind>) {
    spec.zones.retain(|zone| zone.role != Foundation);
    let mut count = 0;
    for kind in kinds {
        for suit in kind.suits {
            spec.zones.push(
                home(
                    count,
                    kind.first,
                    link(kind.step, SuitRule::Same),
                    kind.cards,
                    (count as u8 + 3, 0),
                )
                .fixed_suit(suit),
            );
            if kind.dealt {
                spec.deal.push(DealStep::SpecificCard {
                    role: Foundation,
                    card: Card {
                        rank: kind.first,
                        suit,
                    },
                    face_up: true,
                });
            }
            count += 1;
        }
    }
}

/// Let every foundation take cards of any suit. The first of them, as many as
/// `dealt` has ranks, start with a card.
pub(super) fn whatever_the_suits(spec: &mut GameSpec, dealt: &[Rank]) {
    for home in &mut spec.zones {
        if home.role == Foundation {
            home.fixed_suit = None;
            if let Some(onto) = &mut home.onto_override {
                onto.suit = SuitRule::Any;
            }
        }
    }
    if !dealt.is_empty() {
        spec.deal.push(DealStep::RanksToPiles {
            role: Foundation,
            ranks: dealt.to_vec(),
        });
    }
}

/// `count` single cards in rows, and the waste or else the stock fills every gap.
pub(super) fn singles(spec: &mut GameSpec, count: u8, per_row: u8) {
    columns(spec, count, per_row, 1, 1);
    at_most(spec, 1);
    spec.refill = filled_from(Waste, Some(Stock));
}

/// Gather the columns once the stock is empty and deal one card to each again.
pub(super) fn dealt_again(spec: &mut GameSpec, redeals: u8) {
    spec.gather = Some(GatherRule {
        redeals,
        heights: vec![1; spec.zones_of(Tableau).len()],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    spec.deal.push(DealStep::REST);
}

/// `count` columns in rows, each dealt `cards` cards of which `open` are face up.
pub(super) fn columns(spec: &mut GameSpec, count: u8, per_row: u8, cards: u8, open: u8) {
    spec.zones.extend((0..count).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i % per_row, 1 + i / per_row),
        )
    }));
    spec.deal.push(DealStep::Heights {
        role: Tableau,
        heights: vec![cards; usize::from(count)],
        face_up_tail: open,
    });
    spec.flip_exposed |= open < cards;
}

/// Piles at these places, each dealt `cards` open cards.
pub(super) fn piles_at(spec: &mut GameSpec, places: impl IntoIterator<Item = (u8, u8)>, cards: u8) {
    let first = spec.zones.len();
    let pile = |(at, place)| {
        let name = format!("tableau{}", at + 1);
        ZoneSpec::new(name, Tableau, Layout::Pile, place)
    };
    spec.zones.extend(places.into_iter().enumerate().map(pile));
    spec.deal.push(DealStep::Heights {
        role: Tableau,
        heights: vec![cards; spec.zones.len() - first],
        face_up_tail: cards,
    });
}

/// Reserves of `cards` cards each. Nothing ever goes there.
pub(super) fn reserves(spec: &mut GameSpec, count: u8, cards: u8, open: u8) {
    spec.zones.extend(ZoneSpec::row(
        "reserve",
        Reserve,
        Layout::FanDown,
        count,
        (0, 1),
    ));
    spec.deal.push(DealStep::Heights {
        role: Reserve,
        heights: vec![cards; usize::from(count)],
        face_up_tail: open,
    });
    spec.flip_exposed |= open < cards;
}

/// Columns hold no more than `most` cards.
pub(super) fn at_most(spec: &mut GameSpec, most: u8) {
    for zone in &mut spec.zones {
        if zone.role == Tableau {
            zone.capacity = Some(most);
        }
    }
}

/// Single cards from `source` onto the columns.
pub(super) fn onto_columns(source: ZoneRole, onto: Link, empty: EmptyAccepts) -> MoveRule {
    MoveRule {
        empty,
        ..one(source, Tableau, onto)
    }
}

/// An empty column takes the next card at once.
pub(super) const fn filled_from(from: ZoneRole, fallback: Option<ZoneRole>) -> Option<RefillRule> {
    Some(RefillRule {
        count: 1,
        from,
        to: Tableau,
        fallback,
    })
}

/// Let the top cards of all piles go home, and put the rest of the deck in the stock.
pub(super) fn finished(mut spec: GameSpec) -> Arc<GameSpec> {
    for source in [Tableau, Reserve, Waste] {
        if spec.first_of(source).is_some() {
            spec.rules.push(one(source, Foundation, GAPS_ONLY));
        }
    }
    if spec.first_of(Stock).is_some() && spec.gather.is_none() {
        spec.deal.push(DealStep::REST);
    }
    spec.finish()
}

/// As many redeals as columns: each takes up the next column from the left and spreads
/// its cards over all of them.
pub(super) fn one_column_at_a_time(columns: u8, cards: u8) -> GatherRule {
    GatherRule {
        redeals: columns,
        heights: vec![cards; usize::from(columns)],
        order: GatherOrder::OneColumnFromLeft,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    }
}
