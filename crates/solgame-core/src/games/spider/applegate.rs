use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("applegate", "Applegate", None);

pub fn applegate() -> Arc<GameSpec> {
    Table {
        reserves: 3,
        ..Table::scorpion(1, [vec![(7, 7)], vec![(7, 5); 6]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, applegate, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with three cards in hand instead of a stock.",
        layout: "Seven columns of seven cards. All are open, except the bottom two in each column but the first. Three more open cards lie in reserve.",
        stock: "There is no stock. Play the three reserve cards whenever they fit.",
        tip: "Save the reserve cards for the moment when one of them links two groups.",
        objective: "Complete four runs from King down to Ace, each in a single suit.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A reserve card goes to a column like any other card. Nothing is placed in the reserve.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "reserve"],
    navigation: Navigation::Piles,
});
