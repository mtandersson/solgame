use super::waste_heaps::{heaps, one_home, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("measure", "Measure", None);

pub fn measure() -> Arc<GameSpec> {
    let mut spec = heaps(IDENTITY, 1, 8, UP);
    one_home(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, measure, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Bring all 52 cards onto a single foundation.",
        layout: "Eight heaps start with one open card each. One open card lies beside the stock of 43, and the only foundation starts empty.",
        tip: "Start the foundation with a rank whose next few ranks already lie open.",
        objective: "Build a single foundation of 52 cards up by one rank at a time, whatever the suits. An Ace goes on a King. Any card can start it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one foundation", "eight heaps", "any suit"],
    navigation: Navigation::Piles,
});
