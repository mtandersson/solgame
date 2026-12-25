//! Shared supply, refill and stock recipes.

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

pub(super) const ANY: Link = Link::ANY;

pub(super) fn game(identity: BuiltinIdentity, decks: u8) -> GameSpec {
    GameSpec {
        decks,
        zones: Vec::new(),
        deal: Vec::new(),
        rules: Vec::new(),
        stock: Some(StockPolicy::new(1, Redeals::Limited(0))),
        ..GameSpec::named(identity)
    }
}

pub(super) fn supply(stock: (u8, u8), waste: (u8, u8)) -> Vec<ZoneSpec> {
    vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, stock),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, waste),
    ]
}

pub(super) fn homes(
    grid: impl IntoIterator<Item = (u8, u8)>,
    fixed: bool,
) -> impl Iterator<Item = ZoneSpec> {
    grid.into_iter().enumerate().map(move |(i, grid)| {
        let home = ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            grid,
        )
        .capacity(13);
        if fixed {
            home.fixed_suit(Suit::ALL[i % 4])
        } else {
            home
        }
    })
}

pub(super) fn piles(
    role: ZoneRole,
    name: &'static str,
    grid: impl IntoIterator<Item = (u8, u8)>,
    capacity: Option<u8>,
) -> impl Iterator<Item = ZoneSpec> {
    grid.into_iter().enumerate().map(move |(i, grid)| {
        let layout = if role == ZoneRole::Tableau {
            Layout::FanDown
        } else {
            Layout::Pile
        };
        let pile = ZoneSpec::new(format!("{name}{}", i + 1), role, layout, grid);
        if let Some(cap) = capacity {
            pile.capacity(cap)
        } else {
            pile
        }
    })
}

pub(super) fn builds<const N: usize>(
    sources: [ZoneRole; N],
    to: ZoneRole,
    onto: Link,
    empty: EmptyAccepts,
) -> Vec<MoveRule> {
    sources
        .into_iter()
        .map(|from| MoveRule::single(from, to, onto, empty))
        .collect()
}

pub(super) const fn suited(rank: RankStep) -> Link {
    ANY.step(rank).suits(SuitRule::Same)
}

pub(super) const fn aces_home(fixed: bool) -> DealStep {
    if fixed {
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        }
    } else {
        DealStep::RankToUnsuitedPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        }
    }
}

/// Foundations that take any suit: four Aces for each deck.
pub(super) fn any_suit_homes(spec: &mut GameSpec) {
    for home in &mut spec.zones {
        if home.role == ZoneRole::Foundation {
            home.fixed_suit = None;
        }
    }
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.suit = SuitRule::Any;
        }
    }
}
