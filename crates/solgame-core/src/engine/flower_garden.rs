use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const FLOWER_GARDEN: &str = "flower-garden";
pub const WILDFLOWER: &str = "wildflower";

pub fn flower_garden() -> Arc<GameSpec> {
    build_garden(FLOWER_GARDEN, "Flower Garden", false)
}

pub fn wildflower() -> Arc<GameSpec> {
    build_garden(WILDFLOWER, "Wildflower", true)
}

fn build_garden(id: &str, title: &str, tableau_runs: bool) -> Arc<GameSpec> {
    let mut zones = (0..6)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 2),
            )
        })
        .collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 2),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));
    zones.extend((0..16).map(|flower| {
        ZoneSpec::new(
            format!("bouquet{}", flower + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (flower % 8, flower / 8),
        )
        .capacity(1)
    }));

    let link = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let rules = [ZoneRole::Tableau, ZoneRole::Reserve]
        .into_iter()
        .flat_map(|from| {
            let allows_run = from == ZoneRole::Tableau && tableau_runs;
            [
                MoveRule {
                    from,
                    to: ZoneRole::Tableau,
                    max_run: if allows_run {
                        MaxRun::UnlimitedWithEmptyBuffers
                    } else if from == ZoneRole::Tableau {
                        MaxRun::OneWithEmptyBuffers
                    } else {
                        MaxRun::One
                    },
                    run: if allows_run {
                        Link {
                            rank: RankStep::Descending,
                            suit: SuitRule::Same,
                            ..link
                        }
                    } else {
                        link
                    },
                    onto: Link {
                        rank: RankStep::Descending,
                        ..link
                    },
                    empty: EmptyAccepts::Any,
                },
                MoveRule {
                    from,
                    to: ZoneRole::Foundation,
                    max_run: MaxRun::One,
                    run: link,
                    onto: Link {
                        rank: RankStep::Ascending,
                        suit: SuitRule::Same,
                        ..link
                    },
                    empty: EmptyAccepts::Rank(Rank::Ace),
                },
            ]
        })
        .collect();
    let spec = GameSpec {
        id: GameId::new(id),
        title: title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![6; 6],
                face_up_tail: 6,
            },
            DealStep::OneEach {
                role: ZoneRole::Reserve,
                face_up: true,
            },
        ],
        rules,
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
        .expect("built-in garden game rules are valid");
    Arc::new(spec)
}
