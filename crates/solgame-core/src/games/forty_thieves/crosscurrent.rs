use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const CROSSCURRENT: &str = "crosscurrent";

pub fn crosscurrent() -> Arc<GameSpec> {
    build_table(
        CROSSCURRENT,
        "Crosscurrent",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [3, 1, 2, 4, 3, 1, 2, 4, 3, 1],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(CROSSCURRENT, crosscurrent, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Crosscurrent",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build up or down by alternating colour. Move ordered runs.",
        layout: "1 holding cell. Deal across ten columns (3, 1, 2, 4, 3, 1, 2, 4, 3, 1 cards). Expose up to 1 per column.",
        stock: "Deal 28 stock cards in rows of ten, left to right. Gaps allowed.",
        tip: "Weave a run in both directions before the next row covers it.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build up or down by alternating colour.",
            "Move ordered runs. Any card can lead into a space.",
            "Park a column card in each free cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "runs", "deal rows"],
    navigation: Navigation::Piles,
});
