use std::sync::Arc;

use super::table::{Finish, Table, KINGS_ONLY, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spidike", "Spidike", None);

pub fn spidike() -> Arc<GameSpec> {
    Table {
        empty: KINGS_ONLY,
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(1, (1..=7).map(|height| (height, 1)).collect())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spidike, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Half Spider, half Klondike.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        stock: "Deal one card onto every column, vacant ones too. The last row reaches only the first three columns. No redeal.",
        tip: "Groups move only in one suit. Before a row is dealt, join the suits you can.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Place a card on any card one rank higher, whatever the suits.",
            "Move one card, or an open descending group of one suit.",
            "Only a King, or a run it leads, starts an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["one deck", "stock rows", "kings only"],
    navigation: Navigation::Piles,
});
