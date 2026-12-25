use super::waste_heaps::{heaps, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("numerica-two-decks", "Numerica (2 Decks)", None);

pub fn numerica_two_decks() -> Arc<GameSpec> {
    heaps(IDENTITY, 2, 6, UP).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, numerica_two_decks, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sir Tommy with two decks and six heaps.",
        layout: "Six heaps start empty. One open card lies beside the stock of 103, and eight foundations start empty.",
        tip: "Give Kings a heap of their own, and put low cards on high ones wherever you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "heaps", "single pass"],
});
