use std::sync::Arc;

use super::klondike;
use super::variant_builders::suited_staircase;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trigon", "Trigon", None);
pub const TRIGON: &str = IDENTITY.key;

pub fn trigon() -> Arc<GameSpec> {
    suited_staircase(klondike(1), IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trigon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build down in suit and carry suited sequences together.",
        layout: "7 columns start with a staircase from one to 7 cards, with only each top card exposed. The remaining 24 cards form the stock.",
        tip: "Protect vacant columns for Kings and King-led runs.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["suited sequences", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
