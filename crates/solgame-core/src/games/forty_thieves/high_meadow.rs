use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const HIGH_MEADOW: &str = "high-meadow";

pub fn high_meadow() -> Arc<GameSpec> {
    build_table(
        HIGH_MEADOW,
        "High Meadow",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [7, 6, 5, 4, 3, 2, 3, 4, 5, 6],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(HIGH_MEADOW, high_meadow, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "High Meadow",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build up regardless of suit. Move single cards.",
        layout: "Deal across ten columns (7, 6, 5, 4, 3, 2, 3, 4, 5, 6 cards). Expose up to 1 per column.",
        stock: "Draw 1 at a time from 59 cards. One redeal.",
        tip: "Expose the long columns first and keep low cards ready for a new climb.",
        objective: "Build eight suited foundations from King down to Ace.",
        moves: &[
            "Build up regardless of suit.",
            "Move single cards. Any card can lead into a space.",
            "Draw 1 at a time from 59 cards. One redeal.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "regardless of suit", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
