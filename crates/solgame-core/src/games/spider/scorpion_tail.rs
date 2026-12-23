use std::sync::Arc;

use super::table::{Finish, Table, ALTERNATING, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion-tail", "Scorpion Tail", None);

pub fn scorpion_tail() -> Arc<GameSpec> {
    Table {
        onto: ALTERNATING,
        finish: Finish::Runs(ALTERNATING),
        rows: Some(ROWS),
        ..Table::scorpion(1, [vec![(7, 4); 4], vec![(7, 7); 3]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scorpion_tail, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion built down in alternating colours.",
        layout: "Seven columns of seven cards. The first four hide their bottom three cards; the rest are open. Three cards are left as the stock.",
        stock: "The last three cards go onto the first three columns in one deal.",
        tip: "Two cards fit on every card here. Pick the one that uncovers a hidden card.",
        objective: "Complete four runs from King down to Ace, each in alternating colours.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the other colour.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in alternating colours goes home by itself.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "alternating colours", "single stock row"],
    navigation: Navigation::Piles,
});
