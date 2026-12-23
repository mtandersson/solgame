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
        stock: "Draw one to the waste. When the stock is empty, the waste can be recycled without limit.",
        tip: "Protect vacant columns for Kings and King-led runs.",
        objective: "Build 8 suited foundations from Ace through King.",
        moves: &[
            "Move a card or suited descending run onto the next higher card of the same suit.",
            "Only a King or King-led suited run can fill a vacancy.",
            "Play only the top waste card. Turn an exposed hidden card face up.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["suited sequences", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
