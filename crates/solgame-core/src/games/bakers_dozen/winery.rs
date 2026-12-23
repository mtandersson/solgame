use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;
use crate::games::freecell::table::{columns_then_cells, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("winery", "Winery", None);

pub fn winery() -> Arc<GameSpec> {
    Table {
        deal: columns_then_cells(vec![5; 10]),
        ..Table::new(1, 10, 2)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, winery, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Vineyard with two cells that start full.",
        layout: "Ten columns hold five open cards each, and the last two cards fill the two cells.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Place the two cell cards as soon as you can. The room they take is all you have.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two cells", "alternating colours", "ten columns"],
    navigation: Navigation::Piles,
});
