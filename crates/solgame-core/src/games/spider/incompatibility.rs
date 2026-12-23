use std::sync::Arc;

use super::table::{Finish, Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealRowRule, DealRowWidth, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("incompatibility", "Incompatibility", None);

pub fn incompatibility() -> Arc<GameSpec> {
    Table {
        finish: Finish::Singles,
        rows: Some(DealRowRule {
            width: DealRowWidth::OccupiedOnly,
            per_pile: 1,
            ..ROWS
        }),
        ..Table::spider(2, vec![(5, 1); 10])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, incompatibility, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with single cards going home and empty columns that stay empty.",
        layout: "Ten columns of five cards, only the last one open. The other 54 cards are the stock.",
        stock: "Deal one card onto each column that holds a card. Empty columns get none. No redeal.",
        tip: "The fewer columns you hold, the fewer cards each row brings.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Place a card on any card one rank higher, whatever the suits.",
            "Move one card, or an open descending group of one suit.",
            "Any card or movable group may start an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "single cards home"],
    navigation: Navigation::Piles,
});
