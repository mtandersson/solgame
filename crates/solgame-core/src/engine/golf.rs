//! Non-wrapping Golf as data, matching the native [crate::golf] profile.

use std::sync::Arc;

use super::spec::*;
use crate::golf::{CARDS_PER_COLUMN, COLUMNS};

pub const GOLF_NON_WRAPPING: &str = "golf-non-wrapping";

pub fn golf() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (2, 0)),
    ];
    for column in 0..COLUMNS {
        zones.push(ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column as u8, 1),
        ));
    }
    let spec = GameSpec {
        id: GameId::new(GOLF_NON_WRAPPING),
        title: "Golf".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::BatchEach {
                role: ZoneRole::Tableau,
                count: CARDS_PER_COLUMN as u8,
                face_up: true,
            },
            DealStep::OneEach {
                role: ZoneRole::Waste,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Waste,
            max_run: MaxRun::One,
            run: Link {
                rank: RankStep::Any,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            onto: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            empty: EmptyAccepts::None,
        }],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
        refill: None,
        reach: None,
        clock: None,
        win: WinRule::ZonesEmpty(ZoneRole::Tableau),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
