//! Canfield: a thirteen-card reserve, foundations that start on a base rank set
//! by the first dealt card, wrapping builds and automatic refills from the reserve.

use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const CANFIELD: &str = "canfield";

pub const ACME: &str = "acme";
pub const CHAMELEON: &str = "chameleon";

#[derive(Clone, Copy)]
enum HomeOpening {
    Seeded,
    Aces,
}

struct Profile {
    columns: u8,
    reserve: u8,
    tableau: Link,
    run: MaxRun,
    homes: HomeOpening,
    stock: StockPolicy,
}

pub fn canfield() -> Arc<GameSpec> {
    build(
        CANFIELD,
        "Canfield",
        Profile {
            columns: 4,
            reserve: 13,
            tableau: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            run: MaxRun::Unlimited,
            homes: HomeOpening::Seeded,
            stock: StockPolicy {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        },
    )
}

pub fn acme() -> Arc<GameSpec> {
    build(
        ACME,
        "Acme",
        Profile {
            columns: 4,
            reserve: 13,
            tableau: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            run: MaxRun::One,
            homes: HomeOpening::Aces,
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        },
    )
}

pub fn chameleon() -> Arc<GameSpec> {
    build(
        CHAMELEON,
        "Chameleon",
        Profile {
            columns: 3,
            reserve: 12,
            tableau: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            run: MaxRun::Unlimited,
            homes: HomeOpening::Seeded,
            stock: StockPolicy {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        },
    )
}

fn build(id: &str, title: &str, profile: Profile) -> Arc<GameSpec> {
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
        id: GameId::new(id),
        title: title.into(),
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
            from: ZoneRole::Reserve,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
