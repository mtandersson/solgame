use super::builders::build;
use crate::freecell::Profile;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("freecell", "FreeCell", None);
pub const FREECELL: &str = IDENTITY.key;

pub fn freecell() -> Arc<GameSpec> {
    build(Profile::Classic, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freecell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::Cells), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "All cards are visible. Use four temporary cells to open up moves.",
        layout: "Four columns receive seven cards and four receive six; every card is visible. Four reserve cells start empty.",
        tip: "Keep a cell or a column vacant rather than filling it just because you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open information", "temporary cells"],
    navigation: Navigation::Piles,
});
