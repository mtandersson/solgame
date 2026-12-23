use std::sync::Arc;

use super::builders::Terrace;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("falling-star", "Falling Star", None);

pub fn falling_star() -> Arc<GameSpec> {
    Terrace {
        columns: 8,
        dealt_base: true,
        ..Terrace::SIGNORA
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, falling_star, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Signora with one column less and a first card that the deal picks.",
        layout: "One card starts the foundations. Eight columns have one open card each, eleven open cards form the reserve, and the other 84 are the stock.",
        tip: "Clear a column when the top card of the waste is one you want there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
