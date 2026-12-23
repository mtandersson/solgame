use std::sync::Arc;

use super::builders::{finish_variant, variant};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("relaxed-spider", "Relaxed Spider", None);
pub const RELAXED_SPIDER: &str = IDENTITY.key;

pub fn relaxed_spider() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, IDENTITY);
    spec.deal_row
        .as_mut()
        .expect("Spider stock rows")
        .require_no_empty = false;
    finish_variant(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, relaxed_spider, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Spider,
    rules: RuleText {
        summary: "Keep normal suited runs, but deal a row without filling the gaps first.",
        layout: "Two decks form ten columns, the first four with six cards and the rest with five. Only the top card of each shows.",
        tip: "An empty column can help sort a run, so consider using it before a deal fills it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["runs", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
