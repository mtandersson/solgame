use std::sync::Arc;

use super::table::{columns_then_cells, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("repair", "Repair", None);
pub const REPAIR: &str = IDENTITY.key;

pub fn repair() -> Arc<GameSpec> {
    Table {
        deal: columns_then_cells(vec![10; 10]),
        ..Table::new(2, 10, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, repair, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks of FreeCell that begin with all four cells full.",
        layout: "Ten columns hold ten open cards each. The last four cards fill the four cells.",
        stock: "All cards are dealt; there is no stock.",
        tip: "First find a place for the cards in the cells. Without a free cell, only single cards move.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "filled cells", "four cells"],
    navigation: Navigation::Piles,
});
