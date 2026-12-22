use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

pub const KINGS_FERRY: &str = "kings-ferry";

pub fn kings_ferry() -> Arc<GameSpec> {
    build_table(
        KINGS_FERRY,
        "Kings Ferry",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 1, 2, 1, 2, 3, 4],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(KINGS_FERRY, kings_ferry, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Kings Ferry",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build up regardless of suit. Move ordered runs.",
        layout: "2 holding cells. Deal across ten columns (4, 3, 2, 1, 1, 2, 1, 2, 3, 4 cards). Expose up to 1 per column.",
        stock: "Deal 29 stock cards in rows of ten, left to right. Gaps allowed.",
        tip: "Ferry Kings to their homes before dealing more cards onto the columns.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up regardless of suit.",
            "Move ordered runs. Aces lead into spaces.",
            "Park a column card in each free cell.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "runs", "deal rows"],
    navigation: Navigation::Piles,
});
