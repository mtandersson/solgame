use super::builders::{gap_rows, DESKTOP, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("jungle", "Jungle", None);

pub fn jungle() -> Arc<GameSpec> {
    let grid = GapGrid {
        fit: GapFit::AfterAnySuit,
        redeals: 1,
        ..WITH_ACES
    };
    gap_rows(IDENTITY, grid, Some(0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, jungle, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Move cards of any suit up in rank, but finish with four suited rows.",
        layout: "Four rows of fourteen places. The Aces lie at the left, and each has left a gap where it was dealt.",
        objective: "Build each row from Ace through King in one suit.",
        stock: "When no move remains, use Redeal (D). You can do this once. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put a card in a gap if the card on the left of it is one rank lower. The suits do not matter.",
            "Nothing goes to the right of a King.",
            "The Aces stay where they are.",
            "Only cards that follow their Ace in the same suit count as in order.",
        ],
        tip: "There are up to four cards for every gap. Take the one that opens a useful gap, and keep the suits together near the Aces.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "spaces", "grid", "any suit", "one redeal"],
    navigation: Navigation::Piles,
});
