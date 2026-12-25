use super::builders::{gap_rows, DESKTOP, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("red-moon", "Red Moon", None);

pub fn red_moon() -> Arc<GameSpec> {
    gap_rows(IDENTITY, WITH_ACES, Some(1))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, red_moon, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Every Ace has a gap right behind it.",
        layout: "Four rows of fourteen places. The Aces lie at the left, the place next to each of them is empty, and the other 48 cards fill the rest.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "When no move remains, use Redeal (D). You can do this twice. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a King. The Aces stay where they are.",
        ],
        tip: "The first four moves can only be Twos. Choose the order by the cards that lie behind them.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "grid", "suit sequences", "two redeals"],
});
