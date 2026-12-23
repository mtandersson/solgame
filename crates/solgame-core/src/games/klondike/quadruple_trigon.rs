use std::sync::Arc;

use super::builders::allow_takeback;
use super::double_trigon::double_trigon;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("quadruple-trigon", "Quadruple Trigon", None);

pub fn quadruple_trigon() -> Arc<GameSpec> {
    let mut spec = enlarge(double_trigon(), IDENTITY, 4, 16);
    allow_takeback(&mut spec);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadruple_trigon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build down in suit across sixteen columns dealt from four decks.",
        layout: "Sixteen columns hold one through sixteen cards with only the last one open. The other 72 cards form the stock.",
        stock: "Turn one card at a time onto the waste. The waste can be turned over any number of times.",
        tip: "Four copies of each card give you choices: extend the run that frees a hidden card, and do not hurry low cards home.",
        objective: "Move all 208 cards home: sixteen foundations from Ace to King, four in each suit.",
        moves: &[
            "Build columns downward in the same suit, moving any ordered part of a run.",
            "Only a King, or a run led by a King, can fill an empty column.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit.",
            "You can bring the top card of a foundation back if it fits a column.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "same suit", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
