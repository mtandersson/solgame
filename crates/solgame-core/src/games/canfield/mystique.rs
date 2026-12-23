use std::sync::Arc;

use super::builders::athena_with_reserve;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mystique", "Mystique", None);

pub fn mystique() -> Arc<GameSpec> {
    athena_with_reserve(IDENTITY, 1, 7, 9, Redeals::Limited(0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    mystique,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Between Minerva and Munger: nine cards in the reserve and one pass through the stock.",
            layout: "Seven columns hold four cards each: hidden, open, hidden, open. Nine open cards form the reserve and the other 15 are the stock.",
            tip: "Plan for the Kings: only they start an empty column, and there is no second pass to look for one.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["open reserve", "draw one", "no redeal"],
        navigation: Navigation::Piles,
    },
);
