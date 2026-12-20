use std::sync::Arc;

use super::spec::*;

pub const ROBERT: &str = "robert";

pub fn robert() -> Arc<GameSpec> {
    let adjacent = Link {
        rank: RankStep::AdjacentWrap,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(ROBERT),
        title: "Robert".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones: vec![
            ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
            ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
            ZoneSpec::new("target", ZoneRole::Foundation, Layout::Pile, (2, 0)),
        ],
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Foundation,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Waste,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: adjacent,
            onto: adjacent,
            empty: EmptyAccepts::None,
        }],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(2),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Robert rules are valid");
    Arc::new(spec)
}
