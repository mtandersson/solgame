use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const FIVE_PILES: &str = "five-piles";

pub fn five_piles() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (1, 0)),
        ZoneSpec::new("grace1", ZoneRole::Reserve, Layout::Pile, (3, 0)).capacity(1),
        ZoneSpec::new("grace2", ZoneRole::Reserve, Layout::Pile, (4, 0)).capacity(1),
    ];
    zones.extend((0..5).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));
    let spec = GameSpec {
        id: GameId::new(FIVE_PILES),
        title: "Five Piles".into(),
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
        rules: vec![],
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::DivertFinalPartial {
                to: ZoneRole::Reserve,
            },
        }),
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Tableau, ZoneRole::Reserve],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate()
        .expect("built-in Five Piles rules are valid");
    Arc::new(spec)
}
