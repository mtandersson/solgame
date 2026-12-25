use super::builders::Terrace;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("madame", "Madame", None);

pub fn madame() -> Arc<GameSpec> {
    Terrace {
        decks: 3,
        columns: 10,
        reserve: 15,
        first: Some(10),
        ..Terrace::SIGNORA
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, madame, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Terrace with three decks, where all ten columns offer a first card.",
        layout: "Ten columns start with one open card each. Fifteen open cards form the reserve, and the other 131 are the stock.",
        objective: "Bring all cards to the foundations. Build them up in alternating colours from the rank of the first one, with the Ace after the King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Start by playing the card of a column to a foundation. Its rank starts all foundations, and the stock fills the gap.",
            "Build the columns down in alternating colours, one card at a time. A King goes on an Ace.",
            "The top card of the waste, or of the stock without a waste, fills an empty column at once.",
            "The cards of the reserve go only to the foundations.",
        ],
        tip: "Look at the reserve before you choose. A first rank just below its top cards lets them go soon.",
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
