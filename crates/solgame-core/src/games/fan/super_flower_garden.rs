use std::sync::Arc;

use super::builders::classic_reshuffle_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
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
    family: Family::Fans,
    rules: RuleText {
        summary: "Build down in any suit across open fans; shuffle them when you run out of moves.",
        layout: "Seventeen fans have three face-up cards and the last fan has one. The four suited foundations start empty.",
        stock: "Twice in the game, whenever you like, use Redeal (D) to shuffle the remaining fan cards and deal them again.",
        tip: "Use the flexibility of mixed suits to free a card whose own foundation is ready.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "mixed suits", "two redeals"],
    navigation: Navigation::Piles,
});
