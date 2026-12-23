use std::sync::Arc;

use super::table::{Feed, Table, LOOSE};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("old-carlton", "Old Carlton", None);
pub const OLD_CARLTON: &str = IDENTITY.key;

pub fn old_carlton() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        run: LOOSE,
        ..Table::new(2, 8, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, old_carlton, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Stock rows cover the board, but you may lift any open card with all that lies on it.",
        layout: "Eight columns hold one to eight cards, each with only its last card open. The other 68 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too. The last row reaches only the first four columns. No redeal.",
        tip: "A dealt row seldom blocks you here. Look for open cards deep in a column that fit elsewhere.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build down in alternating colours.",
            "Lift any open card together with every card on top of it; only the lifted card has to fit.",
            "An empty column takes any open card and the cards on it.",
            "Turn up any hidden card you uncover.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "stock rows", "unordered groups"],
    navigation: Navigation::Piles,
});
