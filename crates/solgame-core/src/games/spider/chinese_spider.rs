use std::sync::Arc;

use super::table::{Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealRowRule, GameSpec};
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chinese-spider", "Chinese Spider", None);

pub fn chinese_spider() -> Arc<GameSpec> {
    Table {
        run_suits: Some([Suit::Spades, Suit::Hearts, Suit::Diamonds].repeat(4)),
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(4, vec![(6, 1); 12])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chinese_spider, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "A large Spider with four decks and no clubs.",
        layout: "The spades, hearts and diamonds of four decks. Twelve columns get six cards each, only the last one open. The other 84 cards are the stock.",
        stock: "Deal one card onto each column, seven times in all. Every column needs a card before you deal.",
        tip: "With three suits, good matches are common. Take the one in suit even if it turns up nothing.",
        objective: "Complete twelve runs from King down to Ace, four in each of the three suits.",
        moves: &[
            "Place a card on any card one rank higher, whatever the suits.",
            "Move one card, or an open descending group of one suit.",
            "Any card or movable group may start an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three suits", "twelve columns", "stock rows"],
    navigation: Navigation::Piles,
});
