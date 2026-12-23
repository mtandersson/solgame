use std::sync::Arc;

use super::open_fourteens::open_fourteens;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-fourteens", "Double Fourteens", None);

pub fn double_fourteens() -> Arc<GameSpec> {
    open_fourteens(IDENTITY, 2, [vec![6; 14], vec![5; 4]].concat(), 9)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_fourteens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Fourteen Out with two decks: clear 18 piles in pairs that add up to 14.",
        layout: "Two rows of nine open piles. The first fourteen piles hold six cards each and the last four hold five.",
        tip: "Look for piles that hold both cards of a pair, and get the lower one out in time.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "pairs", "sum 14", "all visible"],
    navigation: Navigation::Piles,
});
