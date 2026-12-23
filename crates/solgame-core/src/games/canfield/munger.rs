use std::sync::Arc;

use super::builders::athena_with_reserve;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("munger", "Munger", None);

pub fn munger() -> Arc<GameSpec> {
    athena_with_reserve(IDENTITY, 1, 7, 7, Redeals::Limited(0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    munger,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Minerva with a smaller reserve and a single pass through the stock.",
            layout: "Seven columns hold four cards each: hidden, open, hidden, open. Seven open cards form the reserve and the other 17 are the stock.",
            tip: "The stock comes only once. Turn a card only when the columns and the reserve offer nothing more.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["open reserve", "draw one", "no redeal"],
        navigation: Navigation::Piles,
    },
);
