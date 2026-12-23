use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE, FOUNDATIONS, KINGS,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spike", "Spike", None);
pub const SPIKE: &str = IDENTITY.key;

pub fn spike() -> Arc<GameSpec> {
    Table::new(1, 7, Feed::Wastes(3)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spike, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "One pass through the stock, spread over three wastes.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        stock: "Each deal puts one card on each of the three wastes, eight times in all. No redeal.",
        tip: "The tops of all three wastes are playable. Clear what you can before the next deal covers them.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            KINGS,
            "Play the top card of any waste.",
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["three wastes", "single pass", "alternating colours"],
    navigation: Navigation::Piles,
});
