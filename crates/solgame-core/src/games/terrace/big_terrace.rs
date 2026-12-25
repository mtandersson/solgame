use super::builders::Terrace;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-terrace", "Big Terrace", None);

pub fn big_terrace() -> Arc<GameSpec> {
    Terrace {
        decks: 4,
        columns: 11,
        reserve: 19,
        first: Some(5),
        ..Terrace::SIGNORA
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_terrace, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Terrace with four decks and a reserve of nineteen.",
        layout: "Five of the eleven columns start with one open card each. Nineteen open cards form the reserve, and the other 184 are the stock.",
        objective: "Bring all cards to the foundations. Build them up in alternating colours from the rank of the first one, with the Ace after the King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Start by playing the card of a column to a foundation. Its rank starts all foundations. After that, the stock fills all empty columns.",
            "Build the columns down in alternating colours, one card at a time. A King goes on an Ace.",
            "The top card of the waste, or of the stock without a waste, fills an empty column at once.",
            "The cards of the reserve go only to the foundations.",
        ],
        tip: "Look at the reserve before you choose. A first rank just below its top cards lets them go soon.",
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
