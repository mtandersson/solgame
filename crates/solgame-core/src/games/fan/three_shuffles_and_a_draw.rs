use std::sync::Arc;

use super::builders::classic_reshuffle_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{GameSpec, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "three-shuffles-and-a-draw",
    "Three Shuffles and a Draw",
    None,
);
pub const THREE_SHUFFLES_AND_A_DRAW: &str = IDENTITY.key;

pub fn three_shuffles_and_a_draw() -> Arc<GameSpec> {
    classic_reshuffle_fan(IDENTITY, SuitRule::Same, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_shuffles_and_a_draw, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Play the open fans and use one draw to free a buried card.",
        layout: "Seventeen fans have three face-up cards and the last fan starts with one. All four foundations start empty.",
        stock: "When no ordinary move remains, use Redeal (D) to shuffle the fan cards. You can redeal twice.",
        tip: "Save your one draw for a buried card that opens several plays. A redeal does not restore it.",
        objective: FOUNDATIONS,
        moves: &[
            "Move one top card at a time. Build down by one rank in the same suit. Empty fans cannot take cards.",
            "Once per game, select any buried face-up card, then select a legal destination in another fan or a foundation. The covering cards stay put.",
            "Build each foundation up from Ace to King in its own suit. Foundation cards cannot return to fans.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "two redeals", "buried-card draw"],
    navigation: Navigation::Piles,
});
