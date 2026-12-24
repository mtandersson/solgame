use super::builders::{swapped, CRIBBAGE_POINTS, DESKTOP, JACKS};
use crate::engine::hands::HandPoints;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("cribbage-shuffle", "Cribbage Shuffle", None);

pub fn cribbage_shuffle() -> Arc<GameSpec> {
    swapped(IDENTITY, HandPoints::Cribbage, 4, 61)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cribbage_shuffle, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Hands,
    rules: RuleText {
        summary: "All 16 cards and the starter lie open: swap them until the hands are worth 61 points.",
        layout: "A square of four by four open cards. The starter lies open below the stock and belongs to every hand.",
        objective: "Earn 61 points or more with the eight hands: the four rows and the four columns.",
        stock: "The other cards are not used.",
        moves: &[
            "Move a card onto another one, and the two change places. You can swap any two cards as often as you like, but not the starter.",
            "Each row and each column is a hand of four cards, with the starter as a fifth.",
            CRIBBAGE_POINTS,
            JACKS,
        ],
        tip: "See what the starter needs to make 15, and spread those cards so that each row and column gets one.",
    },
    difficulty: Difficulty::Easy,
    tags: &["cribbage hands", "open cards", "points"],
    navigation: Navigation::Piles,
});
