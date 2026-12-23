use std::sync::Arc;

use super::builders::{finish, with_decks};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-canfield", "Double Canfield", None);

pub fn double_canfield() -> Arc<GameSpec> {
    finish(with_decks(canfield(), IDENTITY, 2, 5, 13))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    double_canfield,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Canfield with two decks and five columns.",
            layout: "Thirteen cards form the reserve with only the top one open. One card starts the first foundation, and five columns start with one card each. The other 85 cards are the stock.",
            tip: "Every card has a twin, so a card buried in a column is seldom lost. Use up the reserve first.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["two decks", "reserve", "wrapping", "draw three"],
        navigation: Navigation::Piles,
    },
);
