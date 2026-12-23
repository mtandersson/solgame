use std::sync::Arc;

use super::table::{open_staircase, Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE, KINGS,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("eternal-triangle", "Eternal Triangle", None);
pub const ETERNAL_TRIANGLE: &str = IDENTITY.key;

pub fn eternal_triangle() -> Arc<GameSpec> {
    Table {
        opening: open_staircase(),
        takeback: true,
        ..Table::new(2, 10, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eternal_triangle, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Everything on the table is in view, but the stock keeps piling on.",
        layout: "Ten columns hold one to ten open cards. The other 49 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too. The last row reaches only the first nine columns. No redeal.",
        tip: "You can see every obstacle from the start. Plan for a King before you clear a column.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            KINGS,
            "Carry an ordered run as one.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "open tableau", "stock rows"],
    navigation: Navigation::Piles,
});
