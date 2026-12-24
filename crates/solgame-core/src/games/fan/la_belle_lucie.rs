use std::sync::Arc;

use super::builders::classic_reshuffle_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("la-belle-lucie", "La Belle Lucie", None);
pub const LA_BELLE_LUCIE: &str = IDENTITY.key;

pub fn la_belle_lucie() -> Arc<GameSpec> {
    classic_reshuffle_fan(IDENTITY, SuitRule::Same, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, la_belle_lucie, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Uncover Aces from eighteen open fans and shuffle the remaining fans when stuck.",
        layout: "Seventeen fans have three face-up cards and the last fan has one; all four foundations start empty.",
        stock: "Twice in the game, whenever you like, use Redeal (D) to shuffle the fan cards and deal them again.",
        tip: "Try clearing the easiest path to an Ace before using a redeal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "two redeals", "suited building"],
    navigation: Navigation::Piles,
}).also_called(&["Lovely Lucy", "Clover Leaves", "Alexander the Great", "Midnight Oil"]);
