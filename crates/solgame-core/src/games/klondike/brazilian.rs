use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE, KINGS,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brazilian", "Brazilian", None);
pub const BRAZILIAN: &str = IDENTITY.key;

pub fn brazilian() -> Arc<GameSpec> {
    Table {
        takeback: true,
        ..Table::new(2, 10, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, brazilian, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "A ten-column staircase that grows by a row at a time.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. The other 49 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too. The last row reaches only the first nine columns. No redeal.",
        tip: "The long columns hide the most. Work on them before the rows make them longer still.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            KINGS,
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "no redeal"],
    navigation: Navigation::Piles,
});
