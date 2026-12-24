use super::builders::build;
use crate::freecell::Profile;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-off", "Eight Off", None);
pub const EIGHT_OFF: &str = IDENTITY.key;

pub fn eight_off() -> Arc<GameSpec> {
    build(Profile::EightOff, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_off, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCells), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Use eight cells and play one card at a time.",
        layout: "Each of eight columns begins with six open cards. Four of eight reserve cells are already filled.",
        tip: "Keep some cells free and leave an empty column available when you need to move a King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["free cells", "foundations", "same suit", "single card"],
    navigation: Navigation::Piles,
});
