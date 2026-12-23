use std::sync::Arc;

use super::builders::athena_with_reserve;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("minerva", "Minerva", None);

pub fn minerva() -> Arc<GameSpec> {
    athena_with_reserve(IDENTITY, 1, 7, 11, Redeals::Limited(1))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    minerva,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Hidden and open cards take turns in the columns, beside an open reserve.",
            layout: "Seven columns hold four cards each: hidden, open, hidden, open. Eleven open cards form the reserve and the other 13 are the stock.",
            tip: "Play the reserve down early: a low card at its bottom can stop a whole suit.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["open reserve", "draw one", "one redeal"],
        navigation: Navigation::Piles,
    },
);
