use std::sync::Arc;

use super::table::{equal, Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-easthaven", "Double Easthaven", None);
pub const DOUBLE_EASTHAVEN: &str = IDENTITY.key;

pub fn double_easthaven() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        opening: equal(8, 3, 1),
        takeback: true,
        ..Table::new(2, 8, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_easthaven, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Short columns, two decks and ten rows still to come.",
        layout: "Eight columns hold three cards each, the last one open. The other 80 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too, for ten full rows. No redeal.",
        tip: "Try to clear a column early, while most cards are still in the stock.",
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
    tags: &["two decks", "stock rows", "short columns"],
    navigation: Navigation::Piles,
});
