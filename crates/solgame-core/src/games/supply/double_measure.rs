use super::waste_heaps::{heaps, one_home, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-measure", "Double Measure", None);

pub fn double_measure() -> Arc<GameSpec> {
    let mut spec = heaps(IDENTITY, 2, 10, UP);
    one_home(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_measure, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Bring all 104 cards onto a single foundation.",
        layout: "Ten heaps start with one open card each. One open card lies beside the stock of 93, and the only foundation starts empty.",
        objective: "Build a single foundation of 104 cards up by one rank at a time, whatever the suits. An Ace goes on a King. Any card can start it.",
        tip: "The foundation goes round eight times. Spread cards of the same rank over different heaps.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "one foundation", "heaps", "wrapping"],
});
