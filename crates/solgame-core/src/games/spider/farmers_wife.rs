use std::sync::Arc;

use super::table::{Finish, Table, ALTERNATING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("farmers-wife", "Farmer’s Wife", None);

pub fn farmers_wife() -> Arc<GameSpec> {
    Table {
        onto: ALTERNATING,
        finish: Finish::Runs(ALTERNATING),
        reserves: 2,
        ..Table::scorpion(1, [vec![(5, 5); 7], vec![(5, 2); 3]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, farmers_wife, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Three Blind Mice in alternating colours.",
        layout: "Ten columns of five cards. The last three columns hide their bottom three cards; the rest are open. Two more open cards lie in reserve.",
        stock: "There is no stock. Play the two reserve cards whenever they fit.",
        tip: "Most cards have two places to go. Keep the second one in mind when the first is buried.",
        objective: "Complete four runs from King down to Ace, each in alternating colours.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the other colour.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A reserve card goes to a column like any other card. Nothing is placed in the reserve.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in alternating colours goes home by itself.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "alternating colours", "reserve"],
    navigation: Navigation::Piles,
});
