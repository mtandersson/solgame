use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eclipse", "Eclipse", None);

pub fn eclipse() -> Arc<GameSpec> {
    Table {
        opening: equal(13, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 13, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eclipse, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Thirteen columns that the stock covers row by row.",
        layout: "Thirteen columns hold four open cards each. The other 52 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too, four times in all. No redeal.",
        tip: "Before each row, bring home what you can. The new cards will cover it.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move an ordered run of one suit as one.",
            "An empty column takes any single card or movable run.",
            "Play top cards to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "thirteen columns", "stock rows"],
    navigation: Navigation::Piles,
});
