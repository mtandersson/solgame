use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-scorpion", "Double Scorpion", None);

pub fn double_scorpion() -> Arc<GameSpec> {
    Table::scorpion(
        2,
        [vec![(11, 7); 4], vec![(10, 6)], vec![(10, 10); 5]].concat(),
    )
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_scorpion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Two decks of Scorpion with every card on the table.",
        layout: "Eleven cards in each of the first four columns and ten in the other six. The first five columns hide their bottom four cards.",
        stock: "All cards are dealt; there is no stock.",
        tip: "There are two of every card, so look for the twin before you move a long tail.",
        objective: "Complete eight runs from King down to Ace, each in a single suit.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "unordered groups", "same suit"],
    navigation: Navigation::Piles,
});
