use std::sync::Arc;

use super::builders::Terrace;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::{ANY_SUIT, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("roman", "Roman", None);

pub fn roman() -> Arc<GameSpec> {
    Terrace {
        columns_build: ANY_SUIT,
        homes_build: SAME_SUIT,
        ..Terrace::SIGNORA
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, roman, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Columns take any suit, but the foundations want only their own.",
        layout: "Nine columns start with one open card each. Eleven open cards form the reserve, and the other 84 are the stock.",
        tip: "Columns grow easily here. Keep the cards that the reserve waits for near their ends.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
