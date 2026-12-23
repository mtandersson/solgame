use std::sync::Arc;

use super::builders::Terrace;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-signora", "Double Signora", None);

pub fn double_signora() -> Arc<GameSpec> {
    Terrace {
        decks: 4,
        columns: 11,
        reserve: 21,
        ..Terrace::SIGNORA
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_signora, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Signora with four decks, sixteen foundations and a reserve of 21.",
        layout: "Eleven columns start with one open card each. Twenty-one open cards form the reserve, and the other 176 are the stock.",
        tip: "The reserve decides the deal. Choose a first rank that lets several of its cards go in a row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
