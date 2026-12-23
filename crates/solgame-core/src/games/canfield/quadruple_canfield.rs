use std::sync::Arc;

use super::builders::{finish, with_decks};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("quadruple-canfield", "Quadruple Canfield", None);

pub fn quadruple_canfield() -> Arc<GameSpec> {
    finish(with_decks(canfield(), IDENTITY, 4, 8, 39))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadruple_canfield, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Canfield with four decks, 8 columns and a reserve of 39 cards.",
        layout: "39 cards form the reserve with only the top one open. One card starts the first foundation, and eight columns start with one card each. The other 160 cards form the stock.",
        tip: "Play from the reserve whenever you can; it feeds every column you empty.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["four decks", "reserve", "wrapping", "draw three"],
    navigation: Navigation::Piles,
});
