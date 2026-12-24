use super::dumfries::equal_or_lower;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("robin", "Robin", None);

pub fn robin() -> Arc<GameSpec> {
    equal_or_lower(IDENTITY, 12)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, robin, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Dumfries with twelve columns.",
        layout: "Twelve columns start with one open card each. The next card lies open on the waste, and the other 39 are the stock.",
        tip: "Join the twelve single cards into columns first, then start on the stock.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["equal ranks", "whole columns", "alternating colours"],
    navigation: Navigation::Piles,
});
