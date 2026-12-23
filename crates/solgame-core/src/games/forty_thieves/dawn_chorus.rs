use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dawn-chorus", "Dawn Chorus", None);
pub const DAWN_CHORUS: &str = IDENTITY.key;

pub fn dawn_chorus() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [2, 3, 2, 3, 2, 3, 2, 3, 2, 3],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dawn_chorus, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up by matching colour. Move single cards.",
        layout: "3 holding cells. Deal across ten columns (2, 3, 2, 3, 2, 3, 2, 3, 2, 3 cards). Expose up to 1 per column.",
        stock: "Deal 27 stock cards in rows of ten, left to right. Gaps allowed.",
        tip: "Uncover the three-card piles first and save cells for the last seven cards.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up by matching colour.",
            "Move single cards. Any card can lead into a space.",
            "Park a column card in each free cell.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "single card", "deal rows"],
    navigation: Navigation::Piles,
});
