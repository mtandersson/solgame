use std::sync::Arc;

use super::builders::playable_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ceiling-fan", "Ceiling Fan", None);
pub const CEILING_FAN: &str = IDENTITY.key;

pub fn ceiling_fan() -> Arc<GameSpec> {
    playable_fan(IDENTITY, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ceiling_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Fans(9)), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Build four suited foundations from the exposed fans.",
        layout: "Seventeen open fans of three cards plus a final one-card fan. Foundations start empty.",
        tip: "Save a vacant fan for a King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "foundation building"],
    navigation: Navigation::Piles,
});
