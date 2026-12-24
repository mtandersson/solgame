use super::builders::{gap_rows, DESKTOP, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spaces-and-aces", "Spaces and Aces", None);

pub fn spaces_and_aces() -> Arc<GameSpec> {
    let grid = GapGrid {
        firsts_left: false,
        fit: GapFit::Higher,
        redeals: 0,
        ..WITH_ACES
    };
    gap_rows(IDENTITY, grid, Some(0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spaces_and_aces, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Any higher card of the suit fills a gap, but there is no second chance.",
        layout: "Four rows of fourteen places. The first place of each row is empty, and all 52 cards lie face up in the others.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "There is no stock and no redeal.",
        moves: &[
            "Put any Ace in an empty place at the start of a row.",
            "Put a card in another gap if the card on the left of it is a lower one of the same suit. Ranks may be skipped.",
            "Nothing goes to the right of a King.",
        ],
        tip: "Skipping ranks keeps the game alive, but every card must come into its exact place in the end. Do not hurry to place an Ace: it decides the suit of its row.",
    },
    difficulty: Difficulty::Hard,
    tags: &["montana", "spaces", "grid", "suit sequences", "no redeal"],
    navigation: Navigation::Piles,
});
