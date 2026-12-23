use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rainfall", "Rainfall", None);
pub const RAINFALL: &str = IDENTITY.key;

pub fn rainfall() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rainfall, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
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
