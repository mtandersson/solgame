use super::classic::freecell;
use crate::games::jokers::with_loose_jokers;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("obstruction", "Obstruction", None);

pub fn obstruction() -> Arc<GameSpec> {
    with_loose_jokers(freecell(), IDENTITY, Course::JokersBlock).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, obstruction, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 430 }),
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with two jokers that only stand in the way.",
        layout: "All 54 cards, two of them jokers, lie open in eight columns: six of seven cards and two of six. Four cells start empty.",
        objective: "Build the four foundations up in suit from Ace to King. The jokers may stay where they are.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Build the columns down in alternating colours. Any card but a joker can fill an empty column.",
            "A joker can only go to a cell, and it stays there. No card can be put on a joker.",
            "Each cell holds one card. The more cells and columns are empty, the more cards you can move together.",
        ],
        tip: "Each joker costs a cell for the rest of the deal. Take the second one out as late as you can.",
    },
    difficulty: Difficulty::Hard,
    tags: &["jokers", "open information", "temporary cells"],
});
