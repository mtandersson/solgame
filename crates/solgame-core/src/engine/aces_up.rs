use std::sync::Arc;

use super::spec::*;

pub const ACES_UP: &str = "aces-up";

pub fn aces_up() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (1, 0)),
    ];
    zones.extend((0..4).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));
    let spec = GameSpec {
        id: GameId::new(ACES_UP),
        title: "Aces Up".into(),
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
            run: Link {
                rank: RankStep::Any,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            onto: Link {
                rank: RankStep::Never,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            empty: EmptyAccepts::Any,
        }],
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::Full,
        }),
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Never,
            reach: PairReach::Any,
            single: SingleRemoval::Dominated { ace_high: true },
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::CountIn {
            role: ZoneRole::Discard,
            count: 48,
        },
    };
    spec.validate().expect("built-in Aces Up rules are valid");
    Arc::new(spec)
}
