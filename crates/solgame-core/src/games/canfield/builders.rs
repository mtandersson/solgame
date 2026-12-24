//! A reserve, foundations on one rank or on a base rank set by the first dealt
//! card, and automatic refills from the reserve.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, RefillRule, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::games::klondike::table::{Feed, Table, ANY_SUIT};
use crate::games::large::{enlarge, REST};
use crate::{Rank, Suit};

#[derive(Clone, Copy)]
pub(super) enum HomeOpening {
    Seeded,
    /// All four cards of this rank.
    Dealt(Rank),
}

pub(super) struct Profile {
    pub(super) columns: u8,
    pub(super) reserve: u8,
    pub(super) tableau: Link,
    pub(super) run: MaxRun,
    pub(super) homes: HomeOpening,
    pub(super) stock: StockPolicy,
}

pub(super) fn build(identity: BuiltinIdentity, profile: Profile) -> Arc<GameSpec> {
    let start = match profile.homes {
        HomeOpening::Seeded => None,
        HomeOpening::Dealt(rank) => Some(rank),
    };
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("reserve", ZoneRole::Reserve, Layout::Pile, (0, 1)),
    ];
    for (index, suit) in Suit::ALL.into_iter().enumerate() {
        let home = ZoneSpec::new(
            format!("foundation{}", index + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            ((index + 3) as u8, 0),
        )
        .capacity(13);
        zones.push(if start.is_some() {
            home.fixed_suit(suit)
        } else {
            home
        });
    }
    for index in 0..profile.columns {
        zones.push(ZoneSpec::new(
            format!("tableau{}", index + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (index + 1, 1),
        ));
    }
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let build_down = profile.tableau;
    let build_up = Link {
        rank: if start == Some(Rank::Ace) {
            RankStep::Ascending
        } else {
            RankStep::AscendingWrap
        },
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let mut rules = vec![MoveRule {
        from: ZoneRole::Tableau,
        to: ZoneRole::Tableau,
        max_run: profile.run,
        run: build_down,
        onto: build_down,
        empty: EmptyAccepts::Any,
    }];
    for from in [ZoneRole::Waste, ZoneRole::Reserve] {
        rules.push(MoveRule {
            from,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
            run: any,
            onto: build_down,
            empty: EmptyAccepts::Any,
        });
    }
    for from in [ZoneRole::Tableau, ZoneRole::Waste, ZoneRole::Reserve] {
        rules.push(MoveRule {
            from,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: any,
            onto: build_up,
            empty: start.map_or(EmptyAccepts::FoundationBase, EmptyAccepts::Rank),
        });
    }
    let mut deal = Vec::new();
    if let Some(rank) = start {
        deal.push(DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank,
        });
    }
    deal.push(DealStep::Heights {
        role: ZoneRole::Reserve,
        heights: vec![profile.reserve],
        face_up_tail: 1,
    });
    if start.is_none() {
        deal.push(DealStep::Heights {
            role: ZoneRole::Foundation,
            heights: vec![1, 0, 0, 0],
            face_up_tail: 1,
        });
    }
    deal.extend([
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ]);
    let spec = GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal,
        rules,
        stock: Some(profile.stock),
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: true,
        compaction: None,
        refill: Some(RefillRule {
            count: 1,
            from: ZoneRole::Reserve,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    finish(spec)
}

/// Canfield columns that build regardless of suit.
pub(super) const ANY_SUIT_WRAPPING: Link = Link {
    rank: RankStep::DescendingWrap,
    ..ANY_SUIT
};

/// `source` with more decks and columns, and this many cards in the reserve.
/// Keep the choice between a dealt base rank and Aces by calling
/// [`crate::games::large::start_with_aces`] afterwards.
pub(super) fn with_decks(
    source: Arc<GameSpec>,
    identity: BuiltinIdentity,
    decks: u8,
    columns: u8,
    reserve: u8,
) -> GameSpec {
    let mut spec = enlarge(source, identity, decks, columns);
    let mut first_home = vec![0; 4 * usize::from(decks)];
    first_home[0] = 1;
    spec.deal = vec![
        DealStep::Heights {
            role: ZoneRole::Reserve,
            heights: vec![reserve],
            face_up_tail: 1,
        },
        DealStep::Heights {
            role: ZoneRole::Foundation,
            heights: first_home,
            face_up_tail: 1,
        },
        DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        },
        REST,
    ];
    spec
}

/// Lay the reserve out in `piles` open piles, which no longer refill the columns.
pub(super) fn open_reserves(spec: &mut GameSpec, piles: u8, each: u8) {
    spec.zones.retain(|zone| zone.role != ZoneRole::Reserve);
    spec.zones.extend(reserves(piles));
    for step in &mut spec.deal {
        if let DealStep::Heights {
            role: ZoneRole::Reserve,
            heights,
            face_up_tail,
        } = step
        {
            *heights = vec![each; piles.into()];
            *face_up_tail = each;
        }
    }
    spec.refill = None;
}

fn reserves(piles: u8) -> impl Iterator<Item = ZoneSpec> {
    (0..piles).map(move |i| {
        let name = if piles == 1 {
            "reserve".into()
        } else {
            format!("reserve{}", i + 1)
        };
        ZoneSpec::new(name, ZoneRole::Reserve, Layout::FanDown, (i, 2))
    })
}

/// Klondike rules over columns of four cards, hidden and open in turn, with an
/// open reserve beside them.
pub(super) fn athena_with_reserve(
    identity: BuiltinIdentity,
    decks: u8,
    columns: u8,
    reserve: u8,
    redeals: Redeals,
) -> Arc<GameSpec> {
    let mut opening: Vec<_> = [false, true, false, true]
        .map(|face_up| DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up,
        })
        .into();
    opening.push(DealStep::Heights {
        role: ZoneRole::Reserve,
        heights: vec![reserve],
        face_up_tail: reserve,
    });
    let mut spec = Table {
        opening,
        ..Table::new(decks, columns, Feed::Waste { draw: 1, redeals })
    }
    .spec(identity);
    spec.zones.extend(reserves(1));
    let from_waste: Vec<_> = spec
        .rules
        .iter()
        .filter(|rule| rule.from == ZoneRole::Waste)
        .map(|rule| MoveRule {
            from: ZoneRole::Reserve,
            ..*rule
        })
        .collect();
    spec.rules.extend(from_waste);
    finish(spec)
}

pub(super) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in Canfield game is valid");
    Arc::new(spec)
}
