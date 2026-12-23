use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("russian-cell", "Russian Cell", None);

pub fn russian_cell() -> Arc<GameSpec> {
    Table {
        cells: 2,
        ..Table::russian(
            1,
            [vec![(1, 1)], (6..=11).map(|height| (height, 5)).collect()].concat(),
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, russian_cell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Russian Solitaire with two cells to help you along.",
        layout: "The first column holds one open card. The other six hold six to eleven cards, each with its last five open. The two cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Put a card in a cell only to reach a hidden card or a card that can go home.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "Each cell holds one card. Put any top card there.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["unordered groups", "same suit", "two cells"],
    navigation: Navigation::Piles,
});
