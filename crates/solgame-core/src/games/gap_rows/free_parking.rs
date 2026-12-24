use super::builders::{gap_rows, DESKTOP, WITHOUT_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("free-parking", "Free Parking", None);

pub fn free_parking() -> Arc<GameSpec> {
    let grid = GapGrid {
        fit: GapFit::AfterOrBefore,
        ..WITHOUT_ACES
    };
    gap_rows(IDENTITY, grid, None)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, free_parking, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Gaps in which a card may also go in front of the next one of its suit.",
        layout: "Four rows of thirteen places hold all 52 cards face up. The Aces are then set aside, which leaves four gaps.",
        objective: "Build each row from Two through King in one suit, with its gap at the right.",
        stock: "When no move remains, use Redeal (D). You can do this twice. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put any Two in a gap at the start of a row.",
            "Put a card in another gap if the card on the left of it is the next lower one of the same suit.",
            "Or put a card there if the card on the right of the gap is the next higher one of the same suit.",
        ],
        tip: "A gap behind a King is not lost here: it can still be filled from the right. Bring runs together wherever they start and move them home at the end.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "spaces", "grid", "suit sequences", "two redeals"],
    navigation: Navigation::Piles,
});
