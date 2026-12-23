use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("river-junction", "River Junction", None);
pub const RIVER_JUNCTION: &str = IDENTITY.key;

pub fn river_junction() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 1, 2, 2, 3, 3, 2, 2, 1, 1],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, river_junction, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down regardless of suit. Move single cards.",
        layout: "1 holding cell. Deal across ten columns (1, 1, 2, 2, 3, 3, 2, 2, 1, 1 cards). Expose up to 2 per column.",
        tip: "Use either neighbour of a rank to keep every column occupied before dealing.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "single card", "deal rows"],
    navigation: Navigation::Piles,
});
