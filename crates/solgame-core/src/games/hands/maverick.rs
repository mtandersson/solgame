use super::builders::{swapped, ANY_ORDER, DESKTOP};
use crate::engine::hands::HandPoints;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("maverick", "Maverick", None);

pub fn maverick() -> Arc<GameSpec> {
    swapped(IDENTITY, HandPoints::PatHands, 5, 5)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, maverick, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Hands,
    rules: RuleText {
        summary: "Sort 25 cards into five poker hands that are all a straight or better.",
        layout: "Five rows of five open cards.",
        objective: "Make each of the five rows a straight, a flush, a full house, four of a kind or a straight flush.",
        stock: "The other cards are not used.",
        moves: &[
            "Move a card onto another one, and the two change places. You can swap any two cards as often as you like.",
            "Only the rows count, not the columns. Each finished row earns one point.",
            ANY_ORDER,
        ],
        tip: "Most deals can be done. Start with a suit that has exactly five cards, or with the ranks that come in threes.",
    },
    difficulty: Difficulty::Easy,
    tags: &["poker hands", "open cards", "five rows"],
    navigation: Navigation::Piles,
});
