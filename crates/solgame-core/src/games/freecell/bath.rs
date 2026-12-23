use std::sync::Arc;

use super::table::{columns_then_cells, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bath", "Bath", None);
pub const BATH: &str = IDENTITY.key;

pub fn bath() -> Arc<GameSpec> {
    Table {
        deal: columns_then_cells(vec![1, 2, 3, 4, 5, 6, 7, 8, 8, 8]),
        ..Table::new(1, 10, 2)
    }
    .kings_only()
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bath, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Ten uneven columns, only two cells, and gaps for Kings alone.",
        layout: "All 52 cards lie open in ten columns: one to eight cards, then two more columns of eight. The two cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "A cleared column is of no use until a King is free to go there. Free the Kings first.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "Only a King, or a run it leads, starts an empty column. A run may hold one card more than there are empty cells.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two cells", "kings only", "uneven columns"],
    navigation: Navigation::Piles,
});
