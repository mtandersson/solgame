use super::builders::{gap_rows, DESKTOP, WITHOUT_ACES};
use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gaps", "Gaps", None);
pub const GAPS: &str = IDENTITY.key;

pub fn gaps() -> Arc<GameSpec> {
    gap_rows(IDENTITY, WITHOUT_ACES, None)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gaps, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Gaps,
    rules: RuleText {
        summary: "Slide cards into gaps and make four suited rows.",
        layout: "Thirteen open slots per row, four rows. The Aces are set aside, leaving four gaps.",
        stock: "When no move remains, use Redeal (D). You can do this twice.",
        tip: "Control which suit starts a row by choosing the Two that goes into its first slot.",
        objective: "Build each row from Two through King in one suit, with its gap at the right.",
        moves: &[
            "Put any Two in a gap at the start of a row.",
            "For other gaps, move the next card in the same suit as its immediate left neighbor.",
            "A redeal keeps only consecutive suited cards correctly placed from the start of each row.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "spaces", "grid", "suit sequences", "two redeals"],
    navigation: Navigation::Piles,
});
