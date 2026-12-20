use std::sync::Arc;

use super::spec::*;
use crate::{Card, Rank, Suit};

pub const BLACK_HOLE: &str = "black-hole";

pub fn black_hole() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "target",
        ZoneRole::Foundation,
        Layout::Pile,
        (0, 0),
    )];
    zones.extend((0..17).map(|fan| {
        ZoneSpec::new(
            format!("fan{}", fan + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (fan % 9, 1 + fan / 9),
        )
    }));
    let adjacent = Link {
        rank: RankStep::AdjacentWrap,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(BLACK_HOLE),
        title: "Black Hole".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::SpecificCard {
                role: ZoneRole::Foundation,
                card: Card {
                    rank: Rank::Ace,
                    suit: Suit::Spades,
                },
                face_up: true,
            },
            DealStep::RoundRobin {
                role: ZoneRole::Tableau,
                face_up: true,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: adjacent,
            onto: adjacent,
            empty: EmptyAccepts::None,
        }],
        stock: None,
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
        .expect("built-in Black Hole rules are valid");
    Arc::new(spec)
}
