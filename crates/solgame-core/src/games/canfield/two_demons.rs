use std::sync::Arc;

use super::builders::{finish, with_decks};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("two-demons", "Two Demons", None);

pub fn two_demons() -> Arc<GameSpec> {
    finish(with_decks(canfield(), IDENTITY, 2, 8, 40))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    two_demons,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "Canfield with two decks, eight columns and a reserve of forty cards.",
            layout: "Forty cards form the reserve with only the top one open. One card starts the first foundation, and eight columns start with one card each. The other 55 cards are the stock.",
            tip: "More than a third of the cards lie in the reserve. Empty columns often, because each one takes a card from it.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "large reserve", "wrapping", "draw three"],
        navigation: Navigation::Piles,
    },
);
