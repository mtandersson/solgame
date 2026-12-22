use std::sync::Arc;

use super::builders::classic_reshuffle_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{GameSpec, SuitRule};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("super-flower-garden", "Super Flower Garden", None);
pub const SUPER_FLOWER_GARDEN: &str = IDENTITY.key;

pub fn super_flower_garden() -> Arc<GameSpec> {
    classic_reshuffle_fan(IDENTITY, SuitRule::Any, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, super_flower_garden, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Build down in any suit across open fans; shuffle them when you run out of moves.",
        layout: "Seventeen fans have three face-up cards and the last fan has one. The four suited foundations start empty.",
        stock: "When no card move remains, use Redeal (D). You can reshuffle the remaining fan cards twice.",
        tip: "Use the flexibility of mixed suits to free a card whose own foundation is ready.",
        objective: FOUNDATIONS,
        moves: &[
            "Move only the top card of a fan. Build down by one rank, regardless of suit.",
            "Empty fans cannot receive cards. Cards put into suited Ace-to-King foundations stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "mixed suits", "two redeals"],
    navigation: Navigation::Piles,
});
