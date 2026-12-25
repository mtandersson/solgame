use super::builders::by_colour;
use crate::games::klondike::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rouge-forty", "Rouge Forty", None);

pub fn rouge_forty() -> Arc<GameSpec> {
    let table = Table {
        opening: equal(10, 4, 1),
        ..Table::new(2, 10, Feed::Rows)
    };
    by_colour(table, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rouge_forty, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Rouge et Noir with ten equal columns.",
        layout: "Ten columns hold four cards each, with only the last one open. The other 64 cards are the stock.",
        objective: "Four foundations are built up in one colour from Ace to King, two of them red and two black. The other four take whole runs from King to Ace in alternating colours, two of them from a red King and two from a black one.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together.",
            "Only a King, or a run headed by a King, can fill an empty column.",
            "A full run from King to Ace in alternating colours goes to its foundation by itself. Single cards never go there, and no card comes back from the foundations.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "No column is empty at the start. Clear one before the rows from the stock pile up.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "by colour", "stock rows", "runs home"],
    navigation: Navigation::Piles,
});
