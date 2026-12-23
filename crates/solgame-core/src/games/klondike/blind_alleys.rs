use std::sync::Arc;

use super::builders::short_columns;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("blind-alleys", "Blind Alleys", None);
pub const BLIND_ALLEYS: &str = IDENTITY.key;

pub fn blind_alleys() -> Arc<GameSpec> {
    short_columns(IDENTITY.key, IDENTITY.title, 6, 1)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, blind_alleys, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SixSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Work through short columns with one chance to recycle the stock.",
        layout: "Six columns start with two hidden cards and one open card each. The stock holds the other 34.",
        tip: "A gap can take a run of any starting rank. Try to clear a column before using up your recycle.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "six columns", "one redeal"],
    navigation: Navigation::Piles,
});
