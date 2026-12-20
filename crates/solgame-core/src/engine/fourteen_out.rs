use std::sync::Arc;

use super::spec::*;

pub const FOURTEEN_OUT: &str = "fourteen-out";

pub fn fourteen_out() -> Arc<GameSpec> {
    let mut zones = (0..12)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    ));

    let spec = GameSpec {
        id: GameId::new(FOURTEEN_OUT),
        title: "Fourteen Out".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![5, 5, 5, 5, 4, 4, 4, 4, 4, 4, 4, 4],
            face_up_tail: 5,
        }],
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(14),
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau],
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
        .expect("built-in Fourteen Out rules are valid");
    Arc::new(spec)
}
