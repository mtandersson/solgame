use std::sync::Arc;

use super::builders::packed_stock_rows;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Grid, Metadata, Navigation,
    RuleText,
};
use crate::engine::GameSpec;

pub const NOMAD: &str = "nomad";

pub fn nomad() -> Arc<GameSpec> {
    packed_stock_rows(NOMAD, "Nomad", 4, 4, true)
}

pub(crate) const DEFINITION: Definition = Definition::new(NOMAD, nomad, Metadata {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    name: "Nomad",
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build alternating-colour runs and deal rows from the stock.",
        layout: "Eight columns each start with four open cards. A single-card cell starts empty. The other 72 cards form the stock.",
        stock: "Deal one open card to every column, even vacant ones. No redeal.",
        tip: "Use the cell to set a card aside while uncovering the next useful rank.",
        objective: "Build eight suited foundations from Ace through King.",
        moves: &[
            "Move a single card or alternating-colour descending run onto the next higher card of the opposite colour, or into a vacancy.",
            "Foundation tops can return to a legal column or move to the other foundation of their suit when accepted.",
            "The cell can hold a single tableau or foundation top; play its card to a legal tableau or foundation.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "stock rows"],
    navigation: Navigation::Piles,
});
