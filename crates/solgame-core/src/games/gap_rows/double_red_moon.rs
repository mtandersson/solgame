use super::builders::{gap_rows, DESKTOP_FOR_EIGHT, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-red-moon", "Double Red Moon", None);

pub fn double_red_moon() -> Arc<GameSpec> {
    let grid = GapGrid {
        rows: 8,
        ..WITH_ACES
    };
    gap_rows(IDENTITY, grid, Some(1))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_red_moon, CatalogDetails {
    desktop: DESKTOP_FOR_EIGHT,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Eight rows with a gap right behind every Ace.",
        layout: "Eight rows of fourteen places. The Aces lie at the left, the place next to each of them is empty, and the other 96 cards fill the rest.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "When no move remains, use Redeal (D). You can do this twice. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a King. The Aces stay where they are.",
        ],
        tip: "All eight gaps take a Two at first. Begin with the Twos that lie behind a card you can follow up.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "montana", "grid", "suit sequences", "two redeals"],
});
