//! Two-deck Klondike profiles with a one-card draw and a single redeal.

use std::sync::Arc;

use super::spec::*;
use crate::Rank;

pub const DOUBLE_KLONDIKE: &str = "double-klondike";

pub const STEPS: &str = "steps";

pub fn double_klondike() -> Arc<GameSpec> {
    build(
        DOUBLE_KLONDIKE,
        "Double Klondike",
        9,
        EmptyAccepts::Rank(Rank::King),
    )
}

pub fn steps() -> Arc<GameSpec> {
    build(STEPS, "Steps", 7, EmptyAccepts::Any)
}

fn build(id: &str, title: &str, columns: u8, tableau_empty: EmptyAccepts) -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::FanRight, (1, 0)),
    ];
    zones.extend((0..8).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile + 2, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..columns).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));

    let alternating_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let ascending_suit = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let rules = [
        (ZoneRole::Tableau, MaxRun::Unlimited),
        (ZoneRole::Waste, MaxRun::One),
    ]
    .into_iter()
    .flat_map(|(from, max_run)| {
        [
            MoveRule {
                from,
                to: ZoneRole::Tableau,
                max_run,
                run: alternating_down,
                onto: alternating_down,
                empty: tableau_empty,
            },
            MoveRule {
                from,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run: alternating_down,
                onto: ascending_suit,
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
        decks: 2,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Staircase(ZoneRole::Tableau),
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(1),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: true,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
