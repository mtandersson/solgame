//! Canfield: a thirteen-card reserve, foundations that start on a base rank set
//! by the first dealt card, wrapping builds and automatic refills from the reserve.

use std::sync::Arc;

use super::spec::*;

pub const CANFIELD: &str = "canfield";

pub fn canfield() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("reserve", ZoneRole::Reserve, Layout::Pile, (0, 1)),
    ];
    for index in 0..4 {
        zones.push(
            ZoneSpec::new(
                format!("foundation{}", index + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (index + 3, 0),
            )
            .capacity(13),
        );
    }
    for index in 0..4 {
        zones.push(ZoneSpec::new(
            format!("tableau{}", index + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (index + 1, 1),
        ));
    }
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let build_down = Link {
        rank: RankStep::DescendingWrap,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let build_up = Link {
        rank: RankStep::AscendingWrap,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let mut rules = vec![MoveRule {
        from: ZoneRole::Tableau,
        to: ZoneRole::Tableau,
        max_run: MaxRun::Unlimited,
        run: build_down,
        onto: build_down,
        empty: EmptyAccepts::Any,
    }];
    for from in [ZoneRole::Waste, ZoneRole::Reserve] {
        rules.push(MoveRule {
            from,
            to: ZoneRole::Tableau,
            max_run: MaxRun::One,
            run: any,
            onto: build_down,
            empty: EmptyAccepts::Any,
        });
    }
    for from in [ZoneRole::Tableau, ZoneRole::Waste, ZoneRole::Reserve] {
        rules.push(MoveRule {
            from,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: any,
            onto: build_up,
            empty: EmptyAccepts::FoundationBase,
        });
    }
    let spec = GameSpec {
        id: GameId::new(CANFIELD),
        title: "Canfield".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Reserve,
                heights: vec![13],
                face_up_tail: 1,
            },
            // The first foundation takes the base card; the others wait for the same rank.
            DealStep::Heights {
                role: ZoneRole::Foundation,
                heights: vec![1, 0, 0, 0],
                face_up_tail: 1,
            },
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: Some(StockPolicy {
            draw: 3,
            redeals: Redeals::Unlimited,
        }),
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: true,
        compaction: None,
        refill: Some(RefillRule {
            from: ZoneRole::Reserve,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
