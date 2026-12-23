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
        tip: "Uncover the three-card piles first and save cells for the last seven cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "single card", "deal rows"],
    navigation: Navigation::Piles,
});
