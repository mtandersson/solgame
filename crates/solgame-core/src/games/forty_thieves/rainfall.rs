use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const RAINFALL: &str = "rainfall";

pub fn rainfall() -> Arc<GameSpec> {
    build_table(
        RAINFALL,
        "Rainfall",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [2, 2, 2, 2, 2, 2, 2, 2, 2, 2],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(RAINFALL, rainfall, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Rainfall",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down by alternating colour. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (2, 2, 2, 2, 2, 2, 2, 2, 2, 2 cards). Expose up to 1 per column.",
        stock: "Deal 32 stock cards in rows of ten, left to right. Gaps allowed.",
        tip: "Clear space for the last two cards in the first two columns.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down by alternating colour.",
            "Move ordered runs. Any card can lead into a space.",
            "Park a column card in each free cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "runs", "deal rows"],
    navigation: Navigation::Piles,
});
