use super::eight_steps::calculation_with_eight;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("imaginary-thirteen", "Imaginary Thirteen", None);

pub fn imaginary_thirteen() -> Arc<GameSpec> {
    calculation_with_eight(IDENTITY).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, imaginary_thirteen, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Calculation,
    rules: RuleText {
        summary: "Calculation with two decks: eight foundations, each counting in steps of its own.",
        layout: "The eight foundations start at the ranks from Ace to 8. Four holding piles begin empty and one stock card starts face up. The other 95 cards are the stock.",
        objective: "Build the eight foundations to thirteen cards each, ending at King.",
        moves: &[
            "From left to right, the foundations add 1 to 8 to the top rank. Subtract 13 if the sum passes King. Suits do not matter.",
            "The open waste card can go to a foundation or any holding pile. Only a holding pile's top card can move and it must go to a foundation.",
        ],
        tip: "Keep one holding pile for Kings, since every foundation needs its King last.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "arithmetic", "holding piles", "single pass"],
});
