//! Shared supply, refill and stock recipes.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

pub(super) const ANY: Link = Link {
    rank: RankStep::Any,
    colour: ColourRule::Any,
    suit: SuitRule::Any,
};

pub(super) fn game(identity: BuiltinIdentity, decks: u8) -> GameSpec {
    GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks,
        run_suits: None,
        zones: Vec::new(),
        deal: Vec::new(),
        rules: Vec::new(),
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    }
}

pub(super) fn checked(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate()
        .expect("built-in supply game rules are valid");
    Arc::new(spec)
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
        .map(|from| MoveRule {
            from,
            to,
            max_run: MaxRun::One,
            run: ANY,
            onto,
            empty,
        })
        .collect()
}

pub(super) const fn suited(rank: RankStep) -> Link {
    Link {
        rank,
        suit: SuitRule::Same,
        ..ANY
    }
}

pub(super) const fn up(role: ZoneRole) -> DealStep {
    DealStep::OneEach {
        role,
        face_up: true,
    }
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

pub(super) const fn stock_rest() -> DealStep {
    DealStep::Rest {
        role: ZoneRole::Stock,
        face_up: false,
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
