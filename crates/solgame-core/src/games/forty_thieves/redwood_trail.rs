use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const REDWOOD_TRAIL: &str = "redwood-trail";

pub fn redwood_trail() -> Arc<GameSpec> {
    build_table(
        REDWOOD_TRAIL,
        "Redwood Trail",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [2, 2, 2, 4, 4, 4, 4, 2, 2, 2],
            visible: 1,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(REDWOOD_TRAIL, redwood_trail, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Redwood Trail",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down by matching colour. Move single cards.",
        layout: "3 holding cells. Deal across ten columns (2, 2, 2, 4, 4, 4, 4, 2, 2, 2 cards). Expose up to 1 per column.",
        stock: "Draw 2 at a time from 24 cards. Two redeals.",
        tip: "Empty cells matter most late in the deal when several columns have closed.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down by matching colour.",
            "Move single cards. Empty columns stay closed.",
            "Park a column or waste card in a free cell. Draw 2 at a time from 24 cards. Two redeals.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "single card", "draw 2"],
    navigation: Navigation::Piles,
});
