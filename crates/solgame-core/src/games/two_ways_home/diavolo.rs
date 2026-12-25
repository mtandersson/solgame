use super::builders::by_colour;
use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("diavolo", "Diavolo", None);

pub fn diavolo() -> Arc<GameSpec> {
    let table = Table {
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(2),
            },
        )
    };
    by_colour(table, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, diavolo, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Rouge et Noir with a waste that comes round three times.",
        layout: "Nine columns hold one to nine cards, each with only its last card open. The other 59 cards are the stock.",
        objective: "Four foundations are built up in one colour from Ace to King, two of them red and two black. The other four take whole runs from King to Ace in alternating colours, two of them from a red King and two from a black one.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together.",
            "Only a King, or a run headed by a King, can fill an empty column.",
            "A full run from King to Ace in alternating colours goes to its foundation by itself. Single cards never go there, and no card comes back from the foundations.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Four whole runs need four columns. Start them from Kings that you can reach in the first round.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "by colour", "two redeals", "runs home"],
    navigation: Navigation::Piles,
});
