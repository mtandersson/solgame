use super::builders::{gap_rows, DESKTOP_FOR_EIGHT, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("paganini-ii", "Paganini II", None);

pub fn paganini_ii() -> Arc<GameSpec> {
    let grid = GapGrid {
        rows: 8,
        firsts_left: false,
        redeals: 0,
        ..WITH_ACES
    };
    gap_rows(IDENTITY, grid, Some(0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, paganini_ii, CatalogDetails {
    desktop: DESKTOP_FOR_EIGHT,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Eight rows with free places at the left, and no redeal.",
        layout: "Eight rows of fourteen places. The first place of each row is empty, and all 104 cards lie open in the others.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "There is no stock and no redeal.",
        moves: &[
            "Put any Ace in an empty place at the start of a row.",
            "Put a card in another gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a King.",
        ],
        tip: "Any Ace can start any row. Take first the Aces whose places you can fill.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "montana", "grid", "suit sequences", "no redeal"],
});
