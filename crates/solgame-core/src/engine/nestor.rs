use std::sync::Arc;

use super::spec::*;

pub const NESTOR: &str = "nestor";

pub fn nestor() -> Arc<GameSpec> {
    let mut zones = (0..8)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (i, 0),
        )
        .capacity(1)
    }));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    ));
    let spec = GameSpec {
        id: GameId::new(NESTOR),
        title: "Nestor".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::RankDistinctEightBySix {
                role: ZoneRole::Tableau,
            },
            DealStep::OneEach {
                role: ZoneRole::Reserve,
                face_up: true,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::EqualRank,
            reach: PairReach::Any,
            single: SingleRemoval::Never,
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
    spec.validate().expect("built-in Nestor rules are valid");
    Arc::new(spec)
}
