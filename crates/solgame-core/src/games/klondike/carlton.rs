use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carlton", "Carlton", None);
pub const CARLTON: &str = IDENTITY.key;

pub fn carlton() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        takeback: true,
        ..Table::new(2, 8, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carlton, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Eight columns that every stock row makes longer.",
        layout: "Eight columns hold one to eight cards, each with only its last card open. The other 68 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too. The last row reaches only the first four columns. No redeal.",
        tip: "Turn up hidden cards before you deal. Each row buries the runs you have built.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            "An empty column takes any single card or movable run.",
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "no redeal"],
    navigation: Navigation::Piles,
});
