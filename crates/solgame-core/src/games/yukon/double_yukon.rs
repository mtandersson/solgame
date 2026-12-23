use std::sync::Arc;

use super::builders::{checked, opening, wide_yukon};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-yukon", "Double Yukon", None);
pub const DOUBLE_YUKON: &str = IDENTITY.key;

pub fn double_yukon() -> Arc<GameSpec> {
    let mut spec = wide_yukon(IDENTITY);
    spec.deal = vec![opening(std::array::from_fn::<_, 10, _>(|index| {
        (6 + index.min(8) as u8, 6)
    }))];
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_yukon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::WideStock(10)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Free the hidden cards across ten columns in a two-deck Yukon deal.",
        layout: "Each column starts with six open cards; hidden cards form a staircase from zero through eight, with eight in both rightmost columns.",
        tip: "The two rightmost columns hide the most cards. Try to free a useful tail from either side.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "two decks", "ten columns"],
    navigation: Navigation::Piles,
});
