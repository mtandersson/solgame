use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bakers", "Baker’s Game", None);
pub const BAKERS: &str = IDENTITY.key;

pub fn bakers() -> Arc<GameSpec> {
    build(Profile::Bakers, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::Cells), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build same-suit runs and use four cells to make room.",
        layout: "All cards are exposed across eight columns, with four empty reserve cells available at the start.",
        tip: "A spare cell is often more useful than one more card temporarily stored there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["free cells", "foundations", "same suit"],
    navigation: Navigation::Piles,
});
