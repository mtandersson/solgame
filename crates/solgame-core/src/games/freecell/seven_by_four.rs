use std::sync::Arc;

use super::builders::build_with_layout;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("seven-by-four", "Seven by Four", None);
pub const SEVEN_BY_FOUR: &str = IDENTITY.key;

pub fn seven_by_four() -> Arc<GameSpec> {
    build_with_layout(Profile::Classic, IDENTITY, 7, 4)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, seven_by_four, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 210 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Play with seven columns and four temporary cells.",
        layout: "Deal eight cards to each of the first three columns and seven to each of the remaining four. All are face up; four cells start empty.",
        tip: "Keep spaces available so you can carry longer sequences.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open information", "temporary cells"],
    navigation: Navigation::Piles,
});
