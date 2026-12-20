//! Traditional Baker's Dozen on the shared rules engine.

use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const BAKERS_DOZEN: &str = "bakers-dozen";

pub fn bakers_dozen() -> Arc<GameSpec> {
    let mut zones = (0..13)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));

    let run = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(BAKERS_DOZEN),
        title: "Baker's Dozen".into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4; 13],
                face_up_tail: 4,
            },
            DealStep::StableRankFirst {
                role: ZoneRole::Tableau,
                rank: Rank::King,
            },
        ],
        rules: vec![
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Tableau,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Descending,
                    ..run
                },
                empty: EmptyAccepts::None,
            },
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Ascending,
                    suit: SuitRule::Same,
                    ..run
                },
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ],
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
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
