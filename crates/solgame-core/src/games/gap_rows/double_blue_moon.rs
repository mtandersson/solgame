use super::builders::{gap_rows, DESKTOP_FOR_EIGHT, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-blue-moon", "Double Blue Moon", None);

pub fn double_blue_moon() -> Arc<GameSpec> {
    let grid = GapGrid {
        rows: 8,
        ..WITH_ACES
    };
    gap_rows(IDENTITY, grid, Some(0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_blue_moon, CatalogDetails {
    desktop: DESKTOP_FOR_EIGHT,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Eight rows behind eight Aces, with a gap where each Ace was found.",
        layout: "Eight rows of fourteen places. All 104 cards lie open, and the Aces have been moved to the left. The places they left are empty.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "When no move remains, use Redeal (D). You can do this twice. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a King. The Aces stay where they are.",
        ],
        tip: "The Aces need Twos. Look for a Two whose place you can use at once.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "montana", "grid", "suit sequences", "two redeals"],
});
