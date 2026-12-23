use std::sync::Arc;

use super::double_klondike::double_klondike;
use super::variant_builders::suited_staircase;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-trigon", "Double Trigon", None);
pub const DOUBLE_TRIGON: &str = IDENTITY.key;

pub fn double_trigon() -> Arc<GameSpec> {
    suited_staircase(double_klondike(), IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_trigon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build down in suit and carry suited sequences together.",
        layout: "9 columns start with a staircase from one to 9 cards, with only each top card exposed. The remaining 59 cards form the stock.",
        tip: "Protect vacant columns for Kings and King-led runs.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["suited sequences", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
