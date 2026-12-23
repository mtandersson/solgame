use std::sync::Arc;

use super::builders::short_columns;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eastcliff", "Eastcliff", None);
pub const EASTCLIFF: &str = IDENTITY.key;

pub fn eastcliff() -> Arc<GameSpec> {
    short_columns(IDENTITY.key, IDENTITY.title, 7, 0)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eastcliff, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Uncover seven short columns with no second pass through the stock.",
        layout: "Each of the seven columns starts with two hidden cards and one open card. There are 31 cards in the stock.",
        tip: "Use a gap to uncover another card while you still have stock to work with.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "short columns", "single pass"],
    navigation: Navigation::Piles,
});
