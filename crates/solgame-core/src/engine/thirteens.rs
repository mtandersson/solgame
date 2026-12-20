//! Thirteens: pair exposed cards, then replenish the vacated slots.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const THIRTEENS: &str = "thirteens";

pub fn thirteens() -> Arc<GameSpec> {
    let mut zones = (0..10)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                (column, 1),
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
        id: GameId::new(THIRTEENS),
        title: "Thirteens".into(),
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
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: Some(RefillRule {
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
        }),
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
