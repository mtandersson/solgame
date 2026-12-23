use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("two-cell", "Two Cell", None);
pub const TWO_CELL: &str = IDENTITY.key;

pub fn two_cell() -> Arc<GameSpec> {
    Table::new(1, 8, 2).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, two_cell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with only two cells.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. The two cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Use a cell only when you already see how to empty it again.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two cells", "eight columns", "open information"],
    navigation: Navigation::Piles,
});
