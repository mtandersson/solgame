use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const LANTERN_WALK: &str = "lantern-walk";

pub fn lantern_walk() -> Arc<GameSpec> {
    build_table(
        LANTERN_WALK,
        "Lantern Walk",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(LANTERN_WALK, lantern_walk, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Lantern Walk",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) by alternating colour. Move ordered runs.",
        layout: "1 holding cell. Deal across ten columns (1, 2, 3, 4, 5, 5, 4, 3, 2, 1 cards). Expose up to 1 per column.",
        stock: "Draw 3 at a time from 22 cards. One redeal.",
        tip: "Park a waste card in the cell to change which cards surface on the second pass.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) by alternating colour.",
            "Move ordered runs. Any card can lead into a space.",
            "Park a column or waste card in a free cell. Draw 3 at a time from 22 cards. One redeal.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
