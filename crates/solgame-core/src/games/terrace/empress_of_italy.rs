use super::builders::Terrace;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("empress-of-italy", "Empress of Italy", None);

pub fn empress_of_italy() -> Arc<GameSpec> {
    let mut spec = Terrace {
        decks: 4,
        columns: 11,
        reserve: 19,
        first: Some(5),
        ..Terrace::SIGNORA
    }
    .spec(IDENTITY);
    spec.refills_once = true;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, empress_of_italy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Queen of Italy with four decks and a reserve of nineteen.",
        layout: "Five of the eleven columns start with one open card each. Nineteen open cards form the reserve, and the other 184 are the stock.",
        objective: "Bring all cards to the foundations. Build them up in alternating colours from the rank of the first one, with the Ace after the King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Start by playing the card of a column to a foundation. Its rank starts all foundations. After that, the stock fills all empty columns.",
            "Build the columns down in alternating colours, one card at a time. A King goes on an Ace.",
            "Later on, empty columns are not filled for you. The top card of the waste or of another column can go there.",
            "The cards of the reserve go only to the foundations.",
        ],
        tip: "Keep a column empty when you can. It holds any card that is in the way.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
