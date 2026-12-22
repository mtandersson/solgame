use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

pub const SPRING_WELL: &str = "spring-well";

pub fn spring_well() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        SPRING_WELL,
        "Spring Well",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 4, 3, 2, 1, 2, 3],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(SPRING_WELL, spring_well, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Spring Well",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down by alternating colour. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (1, 2, 3, 4, 4, 3, 2, 1, 2, 3 cards). Expose up to 1 per column.",
        stock: "Waste fills gaps automatically. Draw 1 at a time from 27 cards. No redeals.",
        tip: "Wait for a useful waste card before moving the last card out of a column.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down by alternating colour.",
            "Move ordered runs. Any card can lead into a space.",
            "Waste fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "runs", "draw 1"],
    navigation: Navigation::Piles,
});
