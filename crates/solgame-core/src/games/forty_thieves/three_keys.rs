use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("three-keys", "Three Keys", None);
pub const THREE_KEYS: &str = IDENTITY.key;

pub fn three_keys() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::One,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 4, 3, 2, 1, 2, 3, 4, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_keys, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::CellsAndStock,
    rules: RuleText {
        summary: "Build down regardless of suit. Move single cards.",
        layout: "3 holding cells. Deal across ten columns (5, 4, 3, 2, 1, 2, 3, 4, 5, 4 cards). Expose up to 2 per column.",
        tip: "Use the three cells to free a King before you open a space.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
