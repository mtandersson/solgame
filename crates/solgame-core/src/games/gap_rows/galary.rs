use super::builders::{gap_rows, DESKTOP, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("galary", "Galary", None);

pub fn galary() -> Arc<GameSpec> {
    let grid = GapGrid {
        fit: GapFit::AfterOrBefore,
        ..WITH_ACES
    };
    gap_rows(IDENTITY, grid, Some(1))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, galary, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Gaps,
    rules: RuleText {
        summary: "The Aces stand ready, and gaps can be filled from both sides.",
        layout: "Four rows of fourteen places. The Aces lie at the left, the place next to each of them is empty, and the other 48 cards fill the rest.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "When no move remains, use Redeal (D). You can do this twice. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "Or put a card there if the card on the right of the gap is the next higher one of the same suit.",
            "The Aces stay where they are.",
        ],
        tip: "Each Ace waits for its own Two, so look for the Twos first. A gap behind a King can still be filled from the right.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "spaces", "grid", "suit sequences", "two redeals"],
    navigation: Navigation::Piles,
});
