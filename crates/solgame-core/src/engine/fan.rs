use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const FAN: &str = "fan";
pub const TREFOIL: &str = "trefoil";
pub const CRUEL: &str = "cruel";
pub const SHAMROCKS: &str = "shamrocks";
pub const LA_BELLE_LUCIE: &str = "la-belle-lucie";
pub const SCOTCH_PATIENCE: &str = "scotch-patience";
pub const SUPER_FLOWER_GARDEN: &str = "super-flower-garden";
pub const BEAR_RIVER: &str = "bear-river";
pub const THREE_SHUFFLES_AND_A_DRAW: &str = "three-shuffles-and-a-draw";

struct FanRules {
    rank: RankStep,
    suit: SuitRule,
    empty: EmptyAccepts,
    capacity: Option<u8>,
    opening_bottom: Option<Rank>,
    redeal: Option<DealStep>,
    opening: FanOpening,
    homes: FanHomes,
}

#[derive(Clone, Copy)]
enum FanOpening {
    FullDeck,
    AcesHome,
    DealtHomeBase,
}

#[derive(Clone, Copy)]
enum FanHomes {
    Suited,
    Alternating,
    SuitedWrapping,
}

pub fn fan() -> Arc<GameSpec> {
    build_fan(
        FAN,
        "Fan",
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Same,
            empty: EmptyAccepts::Rank(Rank::King),
            capacity: None,
            opening_bottom: None,
            redeal: None,
            opening: FanOpening::FullDeck,
            homes: FanHomes::Suited,
        },
    )
}

pub fn shamrocks() -> Arc<GameSpec> {
    build_fan(
        SHAMROCKS,
        "Shamrocks",
        FanRules {
            rank: RankStep::Adjacent,
            suit: SuitRule::Any,
            empty: EmptyAccepts::None,
            capacity: Some(3),
            opening_bottom: Some(Rank::King),
            redeal: None,
            opening: FanOpening::FullDeck,
            homes: FanHomes::Suited,
        },
    )
}

pub fn trefoil() -> Arc<GameSpec> {
    build_fan(
        TREFOIL,
        "Trefoil",
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Same,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: Some(DealStep::ShuffledFans {
                batch: 3,
                redeals: 2,
                one_buried_draw: false,
            }),
            opening: FanOpening::AcesHome,
            homes: FanHomes::Suited,
        },
    )
}

pub fn cruel() -> Arc<GameSpec> {
    build_fan(
        CRUEL,
        "Cruel",
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Same,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: Some(DealStep::OrderedFans { batch: 4 }),
            opening: FanOpening::AcesHome,
            homes: FanHomes::Suited,
        },
    )
}

pub fn la_belle_lucie() -> Arc<GameSpec> {
    classic_reshuffle_fan(LA_BELLE_LUCIE, "La Belle Lucie", SuitRule::Same, false)
}

pub fn super_flower_garden() -> Arc<GameSpec> {
    classic_reshuffle_fan(
        SUPER_FLOWER_GARDEN,
        "Super Flower Garden",
        SuitRule::Any,
        false,
    )
}

pub fn three_shuffles_and_a_draw() -> Arc<GameSpec> {
    classic_reshuffle_fan(
        THREE_SHUFFLES_AND_A_DRAW,
        "Three Shuffles and a Draw",
        SuitRule::Same,
        true,
    )
}

fn classic_reshuffle_fan(
    id: &str,
    title: &str,
    suit: SuitRule,
    one_buried_draw: bool,
) -> Arc<GameSpec> {
    build_fan(
        id,
        title,
        FanRules {
            rank: RankStep::Descending,
            suit,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: Some(DealStep::ShuffledFans {
                batch: 3,
                redeals: 2,
                one_buried_draw,
            }),
            opening: FanOpening::FullDeck,
            homes: FanHomes::Suited,
        },
    )
}

pub fn scotch_patience() -> Arc<GameSpec> {
    build_fan(
        SCOTCH_PATIENCE,
        "Scotch Patience",
        FanRules {
            rank: RankStep::Descending,
            suit: SuitRule::Any,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: None,
            opening: FanOpening::FullDeck,
            homes: FanHomes::Alternating,
        },
    )
}

pub fn bear_river() -> Arc<GameSpec> {
    build_fan(
        BEAR_RIVER,
        "Bear River",
        FanRules {
            rank: RankStep::AdjacentWrap,
            suit: SuitRule::Same,
            empty: EmptyAccepts::None,
            capacity: Some(3),
            opening_bottom: None,
            redeal: None,
            opening: FanOpening::DealtHomeBase,
            homes: FanHomes::SuitedWrapping,
        },
    )
}

fn build_fan(id: &str, title: &str, profile: FanRules) -> Arc<GameSpec> {
    let row = match profile.redeal {
        Some(DealStep::OrderedFans { .. }) => 6,
        Some(_) if matches!(profile.opening, FanOpening::AcesHome) => 8,
        Some(_) => 9,
        None => 9,
    };
    let mut zones = (0..row * 2)
        .map(|column| {
            let zone = ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column % row, column / row),
            );
            let zone = if matches!(profile.opening, FanOpening::DealtHomeBase) && column >= 15 {
                zone.empty_override(EmptyAccepts::Any)
            } else {
                zone
            };
            match profile.capacity {
                Some(capacity) => zone.capacity(capacity),
                None => zone,
            }
        })
        .collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        let zone = ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13);
        if matches!(profile.homes, FanHomes::Alternating) {
            zone
        } else {
            zone.fixed_suit(suit)
        }
    }));
    let link = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let (home_link, home_open) = match profile.homes {
        FanHomes::Suited => (
            Link {
                rank: RankStep::Ascending,
                suit: SuitRule::Same,
                ..link
            },
            EmptyAccepts::Rank(Rank::Ace),
        ),
        FanHomes::Alternating => (
            Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                ..link
            },
            EmptyAccepts::Rank(Rank::Ace),
        ),
        FanHomes::SuitedWrapping => (
            Link {
                rank: RankStep::AscendingWrap,
                suit: SuitRule::Same,
                ..link
            },
            EmptyAccepts::SharedFoundationBase,
        ),
    };
    let rules = vec![
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: if matches!(profile.opening, FanOpening::DealtHomeBase) {
                MaxRun::OneWithZoneBuffers
            } else {
                MaxRun::One
            },
            run: link,
            onto: Link {
                rank: profile.rank,
                suit: profile.suit,
                ..link
            },
            empty: profile.empty,
        },
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: link,
            onto: home_link,
            empty: home_open,
        },
    ];
    let mut deal = if let Some(redeal) = profile.redeal {
        zones.push(ZoneSpec::new(
            "redeal",
            ZoneRole::Stock,
            Layout::Pile,
            (0, 0),
        ));
        let mut steps = Vec::new();
        if matches!(profile.opening, FanOpening::AcesHome) {
            steps.push(DealStep::RankToSuitPiles {
                role: ZoneRole::Foundation,
                rank: Rank::Ace,
            });
        }
        steps.push(redeal);
        steps
    } else if matches!(profile.opening, FanOpening::DealtHomeBase) {
        vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: [vec![3; 15], vec![2; 3]].concat(),
                face_up_tail: 3,
            },
            DealStep::LastCardToSuitPile {
                role: ZoneRole::Foundation,
            },
        ]
    } else {
        vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: [vec![3; 17], vec![1]].concat(),
            face_up_tail: 3,
        }]
    };
    if let Some(rank) = profile.opening_bottom {
        deal.push(DealStep::StableRankFirst {
            role: ZoneRole::Tableau,
            rank,
        });
    }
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
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in fan game rules are valid");
    Arc::new(spec)
}
