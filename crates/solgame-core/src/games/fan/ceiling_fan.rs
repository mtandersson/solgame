use std::sync::Arc;

use super::builders::playable_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ceiling-fan", "Ceiling Fan", None);
pub const CEILING_FAN: &str = IDENTITY.key;

pub fn ceiling_fan() -> Arc<GameSpec> {
    playable_fan(IDENTITY, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ceiling_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Fans(9)), ..DesktopProfile::DEFAULT },
    family: Family::Other,
    rules: RuleText {
        summary: "Build four suited foundations from the exposed fans.",
        layout: "Seventeen open fans of three cards plus a final one-card fan. Foundations start empty.",
        stock: "All cards start on the board; there is no stock or redeal.",
        tip: "Save a vacant fan for a King.",
        objective: FOUNDATIONS,
        moves: &[
            "Move a single card onto the next higher rank of the opposite colour.",
            "Only a King or a legal King-led run may fill a vacant fan.",
            "Build up in suit from Ace. A foundation top can return to a legal fan.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "foundation building"],
    navigation: Navigation::Piles,
});
