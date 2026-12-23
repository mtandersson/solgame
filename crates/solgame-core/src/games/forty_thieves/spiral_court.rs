use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spiral-court", "Spiral Court", None);
pub const SPIRAL_COURT: &str = IDENTITY.key;

pub fn spiral_court() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [2, 2, 2, 3, 3, 3, 3, 2, 2, 2],
            visible: 3,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spiral_court, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) in suit. Move ordered runs.",
        layout: "3 holding cells. Deal across ten columns (2, 2, 2, 3, 3, 3, 3, 2, 2, 2 cards). All face up.",
        stock: "Deal 28 stock cards in rows of ten, left to right. Fill gaps before dealing.",
        tip: "Move a suited run through an Ace and onto a King to free space for a row.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) in suit.",
            "Move ordered runs. Any card can lead into a space.",
            "Park a column card in each free cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "runs", "deal rows"],
    navigation: Navigation::Piles,
});
