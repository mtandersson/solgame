use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::{equal, Feed, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("elba", "Elba", None);

pub fn elba() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 5, 1),
        ..Table::new(2, 10, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, elba, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Two-deck Klondike with a stock dealt in rows.",
        layout: "Ten columns hold five cards each, with only the last one open. The other 54 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too. The last row reaches only the first four columns. No redeal.",
        tip: "Turn up as many hidden cards as you can before the first row covers them.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down in alternating colours.",
            "Move an ordered run of alternating colours as one.",
            "Only a King, or a run it leads, starts an empty column.",
            "Turn up any hidden card you uncover.",
            "Play top cards to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "kings only"],
    navigation: Navigation::Piles,
});
