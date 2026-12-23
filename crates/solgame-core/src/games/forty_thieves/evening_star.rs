use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("evening-star", "Evening Star", None);
pub const EVENING_STAR: &str = IDENTITY.key;

pub fn evening_star() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 3, 2, 1, 4, 3, 2],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, evening_star, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up in suit. Move single cards.",
        layout: "3 holding cells. Deal across ten columns (1, 2, 3, 4, 3, 2, 1, 4, 3, 2 cards). Expose up to 2 per column.",
        tip: "Use the cells to uncover Kings and save the last open column for low cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "single card", "draw 2"],
    navigation: Navigation::Piles,
});
