use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("three-cell", "ThreeCell", None);
pub const THREE_CELL: &str = IDENTITY.key;

pub fn three_cell() -> Arc<GameSpec> {
    Table::new(1, 8, 3).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_cell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with one cell less.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. The three cells start empty.",
        tip: "An empty column is worth more than a cell. Try to clear one early.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three cells", "eight columns", "open information"],
    navigation: Navigation::Piles,
});
