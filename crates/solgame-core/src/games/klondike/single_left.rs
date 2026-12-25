use super::table::{moves_left, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("single-left", "Single Left", None);

pub fn single_left() -> Arc<GameSpec> {
    let mut spec = Table {
        takeback: true,
        ..Table::new(
            1,
            7,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, single_left, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike where the columns close up to the left.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together.",
            "An empty column at once takes all open cards of the column on its right, and so on to the right.",
            "A column with nothing on its right stays empty until a King, or a run headed by a King, fills it.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "An emptied column takes the open cards on its right, which turns up a hidden card there. Work from the left.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["filled from the right", "draw one", "no redeal"],
});
