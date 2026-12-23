use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("north-wind", "North Wind", None);
pub const NORTH_WIND: &str = IDENTITY.key;

pub fn north_wind() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [6, 5, 4, 3, 2, 1, 1, 2, 3, 4],
            visible: 3,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, north_wind, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build up by alternating colour. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (6, 5, 4, 3, 2, 1, 1, 2, 3, 4 cards). Expose up to 3 per column.",
        stock: "Draw 2 at a time from 21 cards. One redeal.",
        tip: "Move a covered King into view before committing the last holding cell.",
        objective: "Build four suited foundations from King down to Ace.",
        moves: &[
            "Build up by alternating colour.",
            "Move single cards. Any card can lead into a space.",
            "Park a column or waste card in a free cell. Draw 2 at a time from 21 cards. One redeal.",
            "Build foundations by suit from King down to Ace.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "single card", "draw 2"],
    navigation: Navigation::Piles,
});
