use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const BRISTOL: &str = "bristol";

pub fn bristol() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    )];
    zones.extend((0..3).map(|i| {
        ZoneSpec::new(
            format!("waste{}", i + 1),
            ZoneRole::Waste,
            Layout::Pile,
            (i + 1, 0),
        )
    }));
    zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (i + 4, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i, 1),
        )
    }));
    let any = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let rules = [ZoneRole::Tableau, ZoneRole::Waste]
        .into_iter()
        .flat_map(|from| {
            [
                MoveRule {
                    from,
                    to: ZoneRole::Tableau,
                    max_run: MaxRun::One,
                    run: any,
                    onto: Link {
                        rank: RankStep::Descending,
                        ..any
                    },
                    empty: EmptyAccepts::None,
                },
                MoveRule {
                    from,
                    to: ZoneRole::Foundation,
                    max_run: MaxRun::One,
                    run: any,
                    onto: Link {
                        rank: RankStep::Ascending,
                        ..any
                    },
                    empty: EmptyAccepts::Rank(Rank::Ace),
                },
            ]
        })
        .collect();
    let spec = GameSpec {
        id: GameId::new(BRISTOL),
        title: "Bristol".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![3; 8],
                face_up_tail: 3,
            },
            DealStep::StableRankFirst {
                role: ZoneRole::Tableau,
                rank: Rank::King,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Waste,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
        }),
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in Bristol rules are valid");
    Arc::new(spec)
}
