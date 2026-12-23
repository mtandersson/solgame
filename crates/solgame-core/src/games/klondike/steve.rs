use std::sync::Arc;

use super::table::{open_staircase, Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("steve", "Steve", None);
pub const STEVE: &str = IDENTITY.key;

pub fn steve() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        onto: ANY_SUIT,
        run: SAME_SUIT,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(2, 8, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, steve, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build on any suit, but only a run of one suit moves as a whole.",
        layout: "Eight columns hold one to eight open cards. The other 68 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too. The last row reaches only the first four columns. No redeal.",
        tip: "Mixed runs free a card now and cost you later. Keep to one suit when you can.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build down one rank at a time in any suit.",
            "Move several cards together only if they are an ordered run of one suit.",
            "An empty column takes any single card or movable run.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "suited runs", "stock rows"],
    navigation: Navigation::Piles,
});
