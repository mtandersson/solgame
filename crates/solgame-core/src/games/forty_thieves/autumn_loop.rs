use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("autumn-loop", "Autumn Loop", None);
pub const AUTUMN_LOOP: &str = IDENTITY.key;

pub fn autumn_loop() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [3, 4, 5, 4, 3, 3, 4, 5, 4, 3],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, autumn_loop, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) by alternating colour. Move single cards.",
        layout: "2 holding cells. Deal across ten columns (3, 4, 5, 4, 3, 3, 4, 5, 4, 3 cards). Expose up to 2 per column.",
        stock: "Deal 14 stock cards in rows of ten, left to right. Fill gaps before dealing.",
        tip: "Keep a cell available to fill a gap. The last row lands on four columns.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) by alternating colour.",
            "Move single cards. Any card can lead into a space.",
            "Park a column card in each free cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "single card", "deal rows"],
    navigation: Navigation::Piles,
});
