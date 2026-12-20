//! Pair-card games that immediately replenish vacated slots.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const THIRTEENS: &str = "thirteens";

pub const SIMPLE_PAIRS: &str = "simple-pairs";

pub fn thirteens() -> Arc<GameSpec> {
    refill_pairs(
        THIRTEENS,
        "Thirteens",
        10,
        |index| (index, 1),
        PairMatch::Sum(13),
        SingleRemoval::Rank(Rank::King),
    )
}

pub fn simple_pairs() -> Arc<GameSpec> {
    refill_pairs(
        SIMPLE_PAIRS,
        "Simple Pairs",
        9,
        |index| (index % 3, index / 3),
        PairMatch::EqualRank,
        SingleRemoval::Never,
    )
}

fn refill_pairs(
    id: &str,
    title: &str,
    slots: u8,
    grid: impl Fn(u8) -> (u8, u8),
    matching: PairMatch,
    single: SingleRemoval,
) -> Arc<GameSpec> {
    let mut zones = (0..slots)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                grid(column),
            )
            .capacity(1)
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "reserve",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (1, 0),
    ));
    let spec = GameSpec {
        id: GameId::new(id),
        title: title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching,
            reach: PairReach::Any,
            single,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: Some(RefillRule {
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
