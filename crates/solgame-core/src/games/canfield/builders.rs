//! A reserve, foundations on aces or on a base rank set by the first dealt
//! card, and automatic refills from the reserve.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    RefillRule, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

#[derive(Clone, Copy)]
pub(super) enum HomeOpening {
    Seeded,
    Aces,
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
    let aces = matches!(profile.homes, HomeOpening::Aces);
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
        zones.push(if aces { home.fixed_suit(suit) } else { home });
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
        rank: if aces {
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
            empty: if aces {
                EmptyAccepts::Rank(Rank::Ace)
            } else {
                EmptyAccepts::FoundationBase
            },
        });
    }
    let mut deal = Vec::new();
    if aces {
        deal.push(DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        });
    }
    deal.push(DealStep::Heights {
        role: ZoneRole::Reserve,
        heights: vec![profile.reserve],
        face_up_tail: 1,
    });
    if !aces {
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
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
