use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-scorpion", "Double Scorpion", None);

pub fn double_scorpion() -> Arc<GameSpec> {
    Table::scorpion(
        2,
        [vec![(11, 7); 4], vec![(10, 6)], vec![(10, 10); 5]].concat(),
    )
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_scorpion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Two decks of Scorpion with every card on the table.",
        layout: "Eleven cards in each of the first four columns and ten in the other six. The first five columns hide their bottom four cards.",
        tip: "There are two of every card, so look for the twin before you move a long tail.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "unordered groups", "same suit"],
    navigation: Navigation::Piles,
});
