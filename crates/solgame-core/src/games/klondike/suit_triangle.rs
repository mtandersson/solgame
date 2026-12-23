use std::sync::Arc;

use super::table::{Feed, Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, KINGS,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("suit-triangle", "Suit Triangle", None);
pub const SUIT_TRIANGLE: &str = IDENTITY.key;

pub fn suit_triangle() -> Arc<GameSpec> {
    Table {
        onto: SAME_SUIT,
        run: SAME_SUIT,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, suit_triangle, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Ten columns built strictly in suit, with endless redeals.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. The other 49 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. Redeals are unlimited.",
        tip: "Every card has just two places on the table. Send cards home early to keep things moving.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build down one rank at a time in the same suit.",
            KINGS,
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "suited sequences", "unlimited redeals"],
    navigation: Navigation::Piles,
});
