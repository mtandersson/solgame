use super::dumfries::equal_or_lower;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("galloway", "Galloway", None);

pub fn galloway() -> Arc<GameSpec> {
    equal_or_lower(IDENTITY, 7)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, galloway, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Dumfries with one column less.",
        layout: "Seven columns start with one open card each. The next card lies open on the waste, and the other 44 are the stock.",
        tip: "With seven columns every gap counts. Keep one for a card that nothing takes.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["equal ranks", "whole columns", "alternating colours"],
    navigation: Navigation::Piles,
});
