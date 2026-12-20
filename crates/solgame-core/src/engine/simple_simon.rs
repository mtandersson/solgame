//! Simple Simon, the open one-deck Spider relative.

use std::sync::Arc;

use super::spec::*;

pub const SIMPLE_SIMON: &str = "simple-simon";

pub fn simple_simon() -> Arc<GameSpec> {
    let mut zones = (0..10)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("completed{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
        .capacity(13)
    }));

    let same_suit_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let spec = GameSpec {
        id: GameId::new(SIMPLE_SIMON),
        title: "Simple Simon".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![8, 8, 8, 7, 6, 5, 4, 3, 2, 1],
            face_up_tail: 8,
        }],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::UnlimitedWithEmptyBuffers,
            run: same_suit_down,
            onto: Link {
                suit: SuitRule::Any,
                ..same_suit_down
            },
            empty: EmptyAccepts::Any,
        }],
        stock: None,
        deal_row: None,
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: same_suit_down,
        }),
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
