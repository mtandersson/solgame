use super::builders::{placed, CRIBBAGE_POINTS, DESKTOP, JACKS};
use crate::engine::hands::HandPoints;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cribbage-square", "Cribbage Square", None);

pub fn cribbage_square() -> Arc<GameSpec> {
    placed(IDENTITY, HandPoints::Cribbage, 4, 61)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cribbage_square, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Hands,
    rules: RuleText {
        summary: "Place 16 cards in a square and make eight cribbage hands at once.",
        layout: "An empty square of four by four places. The next card lies open below the stock.",
        objective: "Earn 61 points or more with the eight hands: the four rows and the four columns.",
        stock: "The stock turns up the next card as soon as you have placed one. The card that turns up after the sixteenth is the starter, which belongs to every hand.",
        moves: &[
            "Put the open card in any empty place. It stays there.",
            "Each row and each column is a hand of four cards, with the starter as a fifth.",
            CRIBBAGE_POINTS,
            JACKS,
        ],
        tip: "Fives are worth most, since so many cards count as ten. Give them the middle of the square, where the next cards can join them.",
    },
    difficulty: Difficulty::Hard,
    tags: &["cribbage hands", "16 cards", "points"],
    navigation: Navigation::Piles,
})
.also_called(&["Cribbage Squares", "Cribbage Solitaire"]);
