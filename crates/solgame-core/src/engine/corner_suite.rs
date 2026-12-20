use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const CORNER_SUITE: &str = "corner-suite";

pub fn corner_suite() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
    ];
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile + 2, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..9).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));
    let down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let up_suited = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let rules = [
        (ZoneRole::Tableau, EmptyAccepts::None),
        (ZoneRole::Waste, EmptyAccepts::Any),
    ]
    .into_iter()
    .flat_map(|(from, empty)| {
        [
            MoveRule {
                from,
                to: ZoneRole::Tableau,
                max_run: MaxRun::One,
                run: down,
                onto: down,
                empty,
            },
            MoveRule {
                from,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run: up_suited,
                onto: up_suited,
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ]
    })
    .collect();
    let spec = GameSpec {
        id: GameId::new(CORNER_SUITE),
        title: "Corner Suite".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        }],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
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
    spec.validate()
        .expect("built-in Corner Suite rules are valid");
    Arc::new(spec)
}
