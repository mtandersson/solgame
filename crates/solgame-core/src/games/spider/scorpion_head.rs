use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion-head", "Scorpion Head", None);

pub fn scorpion_head() -> Arc<GameSpec> {
    Table {
        cells: 4,
        ..Table::scorpion(1, [vec![(8, 8); 3], vec![(7, 3); 4]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scorpion_head, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with four free cells in place of the stock.",
        layout: "The first three columns hold eight open cards. The other four hold seven, with the bottom four hidden. The four cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Use the cells to lift the few cards that lie on top of a hidden one.",
        objective: "Complete four runs from King down to Ace, each in a single suit.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "Each cell holds one card. Put any top card there.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "four cells"],
    navigation: Navigation::Piles,
});
