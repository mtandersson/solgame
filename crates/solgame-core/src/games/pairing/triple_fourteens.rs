use std::sync::Arc;

use super::open_fourteens::open_fourteens;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("triple-fourteens", "Triple Fourteens", None);

pub fn triple_fourteens() -> Arc<GameSpec> {
    open_fourteens(IDENTITY, 3, [vec![7; 12], vec![6; 12]].concat(), 12)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_fourteens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Fourteen Out with three decks: clear 24 piles in pairs that add up to 14.",
        layout: "Two rows of twelve open piles, seven cards deep in the first row and six in the second.",
        tip: "Work down the piles evenly, so that a rank is not left at the bottom of several piles at once.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "pairs", "sum 14", "all visible"],
    navigation: Navigation::Piles,
});
