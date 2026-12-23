use std::sync::Arc;

use super::builders::build_garden;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wildflower", "Wildflower", None);
pub const WILDFLOWER: &str = IDENTITY.key;

pub fn wildflower() -> Arc<GameSpec> {
    build_garden(IDENTITY, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wildflower, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ReserveRows),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build four foundations with a bouquet, and move suited runs between columns.",
        layout: "Six columns each start with six open cards. Sixteen more sit one by one in the bouquet.",
        tip: "For a descending mixed run, leave one spare empty column per extra suited group. The destination does not count as spare.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["bouquet", "open tableau", "suited runs", "no stock"],
    navigation: Navigation::Piles,
});
