use std::sync::Arc;

use super::table::{Feed, Table, SAME_COLOUR, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS, KINGS,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("smokey", "Smokey", None);
pub const SMOKEY: &str = IDENTITY.key;

pub fn smokey() -> Arc<GameSpec> {
    Table {
        onto: SAME_COLOUR,
        run: SAME_SUIT,
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(2),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, smokey, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Pack red on red and black on black, but only one suit travels together.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        stock: "Draw one card at a time to the waste. The waste can be turned over twice.",
        tip: "When both suits of a colour fit, choose the one that keeps the run movable.",
        objective: FOUNDATIONS,
        moves: &[
            "Build down one rank at a time on a card of the same colour.",
            "Move several cards together only if they are an ordered run of one suit.",
            KINGS,
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["same colour", "suited runs", "two redeals"],
    navigation: Navigation::Piles,
});
