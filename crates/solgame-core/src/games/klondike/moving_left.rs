use crate::games::klondike::table::{moves_left, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("moving-left", "Moving Left", None);

pub fn moving_left() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    moves_left(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, moving_left, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Empty columns are filled from the right by themselves.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. The other 49 cards are the stock.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together.",
            "An empty column at once takes all open cards of the column on its right. Columns that this empties are filled in the same way.",
            "Only when there is nothing on its right does a column stay empty. Then a King, or a run headed by a King, can fill it.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Emptying a column takes the open cards off its neighbour. Choose the column whose neighbour hides the most.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colors", "draw one", "one pass"],
    navigation: Navigation::Piles,
});
