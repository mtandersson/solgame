//! Single-pass Pyramid as data. Equivalent to the legacy [`crate::pyramid`] engine.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const PYRAMID: &str = "pyramid-single-pass";
pub const GIZA: &str = "giza";

pub fn pyramid() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (2, 0)),
        ZoneSpec::new("removed", ZoneRole::Discard, Layout::Pile, (4, 0)),
    ];
    add_pyramid(&mut zones);
    let spec = GameSpec {
        id: GameId::new(PYRAMID),
        title: "Pyramid".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Pyramid,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Pyramid, ZoneRole::Waste],
            to: ZoneRole::Discard,
        }),
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        win: WinRule::ZonesEmpty(ZoneRole::Pyramid),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

fn add_pyramid(zones: &mut Vec<ZoneSpec>) {
    let first_cell = zones.len() as u16;
    let cell = |row: u16, col: u16| ZoneId(first_cell + row * (row + 1) / 2 + col);
    for row in 0..7u16 {
        for col in 0..=row {
            let covers = if row < 6 {
                vec![cell(row + 1, col), cell(row + 1, col + 1)]
            } else {
                vec![]
            };
            zones.push(
                ZoneSpec::new(
                    format!("pyramid{}-{}", row + 1, col + 1),
                    ZoneRole::Pyramid,
                    Layout::Pile,
                    ((6 - row + 2 * col) as u8, row as u8 + 1),
                )
                .capacity(1)
                .blocked_by(covers),
            );
        }
    }
}

pub fn giza() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    )];
    add_pyramid(&mut zones);
    zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i % 4, i / 4),
        )
    }));
    let spec = GameSpec {
        id: GameId::new(GIZA),
        title: "Giza".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Pyramid,
                face_up: true,
            },
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![3; 8],
                face_up_tail: 3,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Pyramid, ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in Giza rules are valid");
    Arc::new(spec)
}
