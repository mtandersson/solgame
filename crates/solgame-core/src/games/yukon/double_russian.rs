use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-russian", "Double Russian", None);

pub fn double_russian() -> Arc<GameSpec> {
    Table::russian(
        2,
        [vec![(5, 5)], (7..=15).map(|height| (height, 6)).collect()].concat(),
    )
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_russian, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Russian Solitaire with two decks and ten columns.",
        layout: "The first column holds five open cards. The other nine hold seven to fifteen cards, each with its last six open.",
        stock: "All cards are dealt; there is no stock.",
        tip: "The columns on the right hide up to nine cards. Start there while you have many moves.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Move any open card with every card on top of it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on, and of the same suit.",
            "Only a King, alone or with the cards on top of it, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "unordered groups", "same suit"],
    navigation: Navigation::Piles,
});
