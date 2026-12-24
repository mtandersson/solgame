use super::builders::{rounds, CRIBBAGE_POINTS, JACKS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("cribbage-patience", "Cribbage Patience", None);

pub fn cribbage_patience() -> Arc<GameSpec> {
    rounds(IDENTITY, 5, 61)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cribbage_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Hands,
    rules: RuleText {
        summary: "Play five rounds of cribbage alone, with every crib your own.",
        layout: "Six open cards are your hand. Two hidden cards lie in the crib above it, with room for two more.",
        objective: "Earn 61 points or more in five rounds.",
        stock: "When the round has been counted, deal (D) the next one: two hidden cards to the crib and six open ones to your hand. There are five rounds.",
        moves: &[
            "Move two cards from your hand to the crib. Then the crib is turned up and the stock gives the starter.",
            "The four cards you kept and the four in the crib are two hands, and the starter belongs to both.",
            CRIBBAGE_POINTS,
            JACKS,
        ],
        tip: "Every crib is yours, so a pair, a five or two cards that make 15 are never lost there.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["cribbage hands", "five rounds", "points"],
    navigation: Navigation::Piles,
});
