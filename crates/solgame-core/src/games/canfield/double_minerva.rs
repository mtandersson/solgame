use std::sync::Arc;

use super::builders::athena_with_reserve;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-minerva", "Double Minerva", None);

pub fn double_minerva() -> Arc<GameSpec> {
    athena_with_reserve(IDENTITY, 2, 9, 13, Redeals::Limited(1))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    double_minerva,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Minerva with two decks and nine columns.",
            layout: "Nine columns hold four cards each: hidden, open, hidden, open. Thirteen open cards form the reserve and the other 55 are the stock.",
            tip: "With two of every card you can choose which one to use. Prefer the one that turns a hidden card.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "open reserve", "one redeal"],
        navigation: Navigation::Piles,
    },
);
