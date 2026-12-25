use super::builders::{gap_rows, DESKTOP_FOR_EIGHT, WITHOUT_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-montana", "Double Montana", None);

pub fn double_montana() -> Arc<GameSpec> {
    let grid = GapGrid {
        rows: 8,
        ..WITHOUT_ACES
    };
    gap_rows(IDENTITY, grid, None)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_montana, CatalogDetails {
    desktop: DESKTOP_FOR_EIGHT,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Gaps with two decks in eight rows.",
        layout: "Eight rows of thirteen places. The eight Aces are set aside, which leaves eight gaps.",
        objective: "Build each row from Two through King in one suit, with its gap at the right.",
        stock: "When no move remains, use Redeal (D). You can do this twice. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put any Two in a gap at the start of a row.",
            "Put a card in another gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a King.",
        ],
        tip: "There are two cards for most gaps. Take the one that opens a gap where you can go on.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "montana", "grid", "suit sequences", "two redeals"],
});
