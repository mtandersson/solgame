use std::sync::Arc;

use super::spec::*;

pub const TRUSTY_TWELVE: &str = "trusty-twelve";

pub fn trusty_twelve() -> Arc<GameSpec> {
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
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(TRUSTY_TWELVE),
        title: "Trusty Twelve".into(),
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
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
            run: any,
            onto: Link {
                rank: RankStep::Descending,
                ..any
            },
            empty: EmptyAccepts::None,
        }],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: Some(RefillRule {
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::ZonesEmpty(ZoneRole::Stock),
    };
    spec.validate()
        .expect("built-in Trusty Twelve rules are valid");
    Arc::new(spec)
}
