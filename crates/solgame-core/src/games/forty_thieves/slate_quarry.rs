use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const SLATE_QUARRY: &str = "slate-quarry";

pub fn slate_quarry() -> Arc<GameSpec> {
    build_table(
        SLATE_QUARRY,
        "Slate Quarry",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [4, 4, 4, 4, 2, 2, 4, 4, 4, 4],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(SLATE_QUARRY, slate_quarry, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Slate Quarry",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down in suit. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (4, 4, 4, 4, 2, 2, 4, 4, 4, 4 cards). Expose up to 1 per column.",
        stock: "Deal 16 stock cards in rows of ten, left to right. Gaps allowed.",
        tip: "Dig into the deep columns while a new row can still refill the short ones.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down in suit.",
            "Move single cards. Empty columns stay closed.",
            "Park a column card in each free cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "single card", "deal rows"],
    navigation: Navigation::Piles,
});
