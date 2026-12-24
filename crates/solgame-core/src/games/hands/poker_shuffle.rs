use super::builders::{swapped, ANY_ORDER, DESKTOP, POKER_POINTS};
use crate::engine::hands::HandPoints;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("poker-shuffle", "Poker Shuffle", None);

pub fn poker_shuffle() -> Arc<GameSpec> {
    swapped(IDENTITY, HandPoints::Poker, 5, 200)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, poker_shuffle, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Hands,
    rules: RuleText {
        summary: "All 25 cards lie open: swap them until the ten poker hands are worth 200 points.",
        layout: "A square of five by five open cards.",
        objective: "Earn 200 points or more with the ten hands: the five rows and the five columns.",
        stock: "The other cards are not used.",
        moves: &[
            "Move a card onto another one, and the two change places. You can swap any two cards as often as you like.",
            "Each row and each column is a hand of five cards.",
            POKER_POINTS,
            ANY_ORDER,
        ],
        tip: "Count the suits first: rows that are flushes leave the columns free for pairs, threes and straights.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["poker hands", "open cards", "points"],
    navigation: Navigation::Piles,
});
