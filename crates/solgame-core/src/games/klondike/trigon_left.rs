use crate::games::klondike::table::{moves_left, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trigon-left", "Trigon Left", None);

pub fn trigon_left() -> Arc<GameSpec> {
    let mut spec = Table {
        onto: SAME_SUIT,
        run: SAME_SUIT,
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .spec(IDENTITY);
    moves_left(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trigon_left, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Trigon where empty columns are filled from the right.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        moves: &[
            "Build the columns down in suit. Cards in sequence move together.",
            "An empty column at once takes all open cards of the column on its right. Columns that this empties are filled in the same way.",
            "Only when there is nothing on its right does a column stay empty. Then a King, or a run headed by a King, can fill it.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Each card fits on one other only. Let the gaps do the digging: every one of them bares a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["suited sequences", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
