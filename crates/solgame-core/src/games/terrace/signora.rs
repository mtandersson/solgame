use std::sync::Arc;

use super::builders::Terrace;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("signora", "Signora", None);

pub fn signora() -> Arc<GameSpec> {
    Terrace::SIGNORA.build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, signora, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Choose the first foundation yourself, then work free a long reserve.",
        layout: "Nine columns start with one open card each. Eleven open cards form the reserve, and the other 84 are the stock.",
        tip: "Look at the reserve before you choose. A first rank just below its top cards lets them go soon.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
