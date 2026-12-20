use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const FAN: &str = "fan";
pub const TREFOIL: &str = "trefoil";
pub const CRUEL: &str = "cruel";
pub const SHAMROCKS: &str = "shamrocks";

struct FanRules {
    rank: RankStep,
    suit: SuitRule,
    empty: EmptyAccepts,
    capacity: Option<u8>,
    opening_bottom: Option<Rank>,
    redeal: Option<DealStep>,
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
            }),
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
        },
    )
}

fn build_fan(id: &str, title: &str, profile: FanRules) -> Arc<GameSpec> {
    let row = match profile.redeal {
        Some(DealStep::OrderedFans { .. }) => 6,
        Some(_) => 8,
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
            match profile.capacity {
                Some(capacity) => zone.capacity(capacity),
                None => zone,
            }
        })
        .collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));
    let link = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let rules = vec![
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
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
            onto: Link {
                rank: RankStep::Ascending,
                suit: SuitRule::Same,
                ..link
            },
            empty: EmptyAccepts::Rank(Rank::Ace),
        },
    ];
    let mut deal = if let Some(redeal) = profile.redeal {
        zones.push(ZoneSpec::new(
            "redeal",
            ZoneRole::Stock,
            Layout::Pile,
            (0, 0),
        ));
        vec![
            DealStep::RankToSuitPiles {
                role: ZoneRole::Foundation,
                rank: Rank::Ace,
            },
            redeal,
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
