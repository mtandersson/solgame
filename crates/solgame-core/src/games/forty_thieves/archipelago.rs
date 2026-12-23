use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("archipelago", "Archipelago", None);
pub const ARCHIPELAGO: &str = IDENTITY.key;

pub fn archipelago() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        IDENTITY,
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 5, 1, 5, 1, 5, 1, 5, 1, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, archipelago, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up or down in suit. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (1, 5, 1, 5, 1, 5, 1, 5, 1, 5 cards). Expose up to 1 per column.",
        tip: "Empty the short islands first to pull useful pairs from the waste.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "in suit", "single card", "draw 2"],
    navigation: Navigation::Piles,
});
