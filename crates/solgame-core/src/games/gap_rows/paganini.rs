use super::builders::{gap_rows, DESKTOP, WITH_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("paganini", "Paganini", None);

pub fn paganini() -> Arc<GameSpec> {
    let grid = GapGrid {
        columns: 10,
        ranks: (Rank::Ace, Rank::King),
        redeals: 1,
        ..WITH_ACES
    };
    let mut spec = Arc::unwrap_or_clone(gap_rows(IDENTITY, grid, Some(0)));
    spec.left_out = vec![Rank::Two, Rank::Three, Rank::Four, Rank::Five];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, paganini, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Even), ..DESKTOP },
    family: Family::Gaps,
    rules: RuleText {
        summary: "Gaps with a short deck, where a Six follows the Ace.",
        layout: "Four rows of ten places. The deck has no cards from Two to Five. The Aces lie at the left, and each has left a gap where it was dealt.",
        objective: "Build each row in one suit: Ace, then Six through King.",
        stock: "When no move remains, use Redeal (D). You can do this once. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "The Six is the next card after the Ace.",
            "Nothing goes to the right of a King. The Aces stay where they are.",
        ],
        tip: "Every Ace needs its own Six first. Free the places behind the Aces before anything else.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "grid", "short deck", "one redeal"],
});
