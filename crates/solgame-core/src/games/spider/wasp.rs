use std::sync::Arc;

use super::table::{Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wasp", "Wasp", None);

pub fn wasp() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        rows: Some(ROWS),
        ..Table::scorpion(1, [vec![(7, 4); 4], vec![(7, 7); 3]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wasp, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with gaps that take any card.",
        layout: "Seven columns of seven cards. The first four hide their bottom three cards; the rest are open. Three cards are left as the stock.",
        stock: "The last three cards go onto the first three columns in one deal.",
        tip: "Use a gap to lift a card off the one you need, then fill it again on purpose.",
        objective: "Complete four runs from King down to Ace, each in a single suit.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Any open card, with the cards on top of it, may start an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["unordered groups", "same suit", "any card in gaps"],
    navigation: Navigation::Piles,
});
