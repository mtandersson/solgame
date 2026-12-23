use std::sync::Arc;

use super::builders::emperor_family;
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{GameSpec, MaxRun};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("emperor", "Emperor", None);
pub const EMPEROR: &str = IDENTITY.key;

pub fn emperor() -> Arc<GameSpec> {
    emperor_family(IDENTITY, MaxRun::OneWithEmptyBuffers)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, emperor, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down in alternating colours, moving one card at a time.",
        layout: "Each of ten columns starts with three hidden cards below one exposed card. The 64 undealt cards become the stock.",
        tip: "Clear a column to make space for a single card of any rank.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colors", "single cards", "no redeal"],
    navigation: Navigation::Piles,
});
