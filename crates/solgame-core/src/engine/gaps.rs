use std::sync::Arc;

use super::spec::*;

pub const GAPS: &str = "gaps";

pub fn gaps() -> Arc<GameSpec> {
    let mut zones = (0..52)
        .map(|i| {
            ZoneSpec::new(
                format!("grid{}", i + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                (i % 13, i / 13),
            )
            .capacity(1)
        })
        .collect::<Vec<_>>();
    // The vacant Stock slot is the shared manual redeal control, not a card supply.
    zones.push(ZoneSpec::new(
        "redeal",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 4),
    ));
    zones.push(ZoneSpec::new(
        "aces",
        ZoneRole::Discard,
        Layout::Pile,
        (12, 4),
    ));

    let spec = GameSpec {
        id: GameId::new(GAPS),
        title: "Gaps".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::SuitedGapRows { redeals: 2 },
    };
    spec.validate().expect("built-in Gaps rules are valid");
    Arc::new(spec)
}
