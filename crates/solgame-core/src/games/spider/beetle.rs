use std::sync::Arc;

use super::table::{Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealRowRule, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("beetle", "Beetle", None);

pub fn beetle() -> Arc<GameSpec> {
    Table {
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(2, [vec![(6, 6); 4], vec![(5, 5); 6]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, beetle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with every card on the table in plain sight.",
        layout: "Ten columns of open cards: six cards in each of the first four and five in the others. The other 50 cards are the stock.",
        stock: "Deal one card onto each column, five times in all. Every column needs a card before you deal.",
        tip: "You can see the whole table, so plan each run before you start to build it.",
        objective: "Complete eight runs from King down to Ace, each in a single suit.",
        moves: &[
            "Place a card on any card one rank higher, whatever the suits.",
            "Move one card, or an open descending group of one suit.",
            "Any card or movable group may start an empty column.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
