use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lantern-walk", "Lantern Walk", None);
pub const LANTERN_WALK: &str = IDENTITY.key;

pub fn lantern_walk() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lantern_walk, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) by alternating colour. Move ordered runs.",
        layout: "1 holding cell. Deal across ten columns (1, 2, 3, 4, 5, 5, 4, 3, 2, 1 cards). Expose up to 1 per column.",
        tip: "Park a waste card in the cell to change which cards surface on the second pass.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by alternating colour", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
