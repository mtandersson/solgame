use std::sync::Arc;

use super::builders::Terrace;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};
use crate::games::klondike::table::SAME_SUIT;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("colonel", "Colonel", None);

pub fn colonel() -> Arc<GameSpec> {
    Terrace {
        columns: 10,
        columns_build: SAME_SUIT,
        homes_build: SAME_SUIT,
        max_run: MaxRun::Unlimited,
        redeals: 1,
        ..Terrace::SIGNORA
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, colonel, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Signora in one suit, with runs that move together and a second pass.",
        layout: "Ten columns start with one open card each. Eleven open cards form the reserve, and the other 83 are the stock.",
        tip: "With only one suit to build on, keep both copies of a card in mind before you bury one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "one redeal"],
    navigation: Navigation::Piles,
});
