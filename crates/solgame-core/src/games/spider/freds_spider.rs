use std::sync::Arc;

use super::table::{Finish, Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("freds-spider", "Fred’s Spider", None);

pub fn freds_spider() -> Arc<GameSpec> {
    Table {
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(5, 5); 10])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freds_spider, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "An open Spider where cards go home one by one.",
        layout: "Ten columns of five open cards. The other 54 cards are the stock.",
        stock: "Deal one card onto every column, vacant ones too. The last row reaches only the first four columns. No redeal.",
        tip: "Bring the Aces and Twos home early, and the columns shorten by themselves.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Place a card on any card one rank higher, whatever the suits.",
            "Move one card, or an open descending group of one suit.",
            "Any card or movable group may start an empty column.",
            "Send single top cards home, from Ace to King in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["open tableau", "two decks", "single cards home"],
    navigation: Navigation::Piles,
});
