use super::builders::{placed, ANY_ORDER, DESKTOP, POKER_POINTS};
use crate::engine::hands::HandPoints;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("poker-squares", "Poker Squares", None);

pub fn poker_squares() -> Arc<GameSpec> {
    placed(IDENTITY, HandPoints::Poker, 5, 100)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, poker_squares, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Hands,
    rules: RuleText {
        summary: "Place 25 cards in a square and make ten poker hands at once.",
        layout: "An empty square of five by five places. The next card lies open below the stock.",
        objective: "Earn 100 points or more with the ten hands: the five rows and the five columns.",
        stock: "The stock turns up the next card as soon as you have placed one. The cards left at the end are not used.",
        moves: &[
            "Put the open card in any empty place. It stays there.",
            "Each row and each column is a hand of five cards.",
            POKER_POINTS,
            ANY_ORDER,
        ],
        tip: "Collect one suit in each row and equal ranks in each column. Give the cards that fit nowhere a row and a column of their own.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["poker hands", "25 cards", "points"],
    navigation: Navigation::Piles,
})
.also_called(&["Poker Square", "Poker Solitaire"]);
