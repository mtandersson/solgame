use std::sync::Arc;

use super::table::{columns_then_cells, Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-sea-towers", "Double Sea Towers", None);
pub const DOUBLE_SEA_TOWERS: &str = IDENTITY.key;

pub fn double_sea_towers() -> Arc<GameSpec> {
    Table {
        build: SAME_SUIT,
        deal: columns_then_cells(vec![9; 11]),
        ..Table::new(2, 11, 9)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_sea_towers, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks, eleven towers and nine cells, five of them taken.",
        layout: "Eleven columns hold nine open cards each. The last five cards fill five of the nine cells.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Empty the filled cells early. Every free cell lengthens the run you can carry.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "same suit", "nine cells"],
    navigation: Navigation::Piles,
});
