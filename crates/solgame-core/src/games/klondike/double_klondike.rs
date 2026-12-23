use std::sync::Arc;

use super::variant_builders::two_deck_staircase;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, KINGS,
};
use crate::engine::{EmptyAccepts, GameSpec};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-klondike", "Double Klondike", None);
pub const DOUBLE_KLONDIKE: &str = IDENTITY.key;

pub fn double_klondike() -> Arc<GameSpec> {
    two_deck_staircase(IDENTITY, 9, EmptyAccepts::Rank(Rank::King))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_klondike, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::NineCompact),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Play with two decks, building eight foundations in suit.",
        layout: "Nine columns hold one through nine cards with only their tips open. The remaining 59 cards form the stock.",
        stock: "Draw one card at a time onto the waste. When the stock runs out, the waste may be recycled once.",
        tip: "Keep both foundation piles of a suit within reach so either copy of its next card has a home.",
        objective: "Build eight foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            KINGS,
            "Carry an exposed descending run in alternating colours, or play just the top card of the waste.",
            "Start an empty foundation with any Ace, then build up in that suit. The other Ace of that suit starts a separate foundation.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colors", "draw one", "one redeal"],
    navigation: Navigation::Piles,
});
