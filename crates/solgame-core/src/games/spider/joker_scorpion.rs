use std::sync::Arc;

use super::scorpion::scorpion;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::jokers::with_jokers;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("joker-scorpion", "Joker Scorpion", None);

pub fn joker_scorpion() -> Arc<GameSpec> {
    with_jokers(scorpion(), IDENTITY, (6, 0))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, joker_scorpion, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 430 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with two jokers that stand in for the cards you miss.",
        layout: "Seven columns hold seven cards each. Only the first four columns hide their bottom three cards. The other five cards form the stock. Two jokers are shuffled in with the deck.",
        tip: "A joker lets you carry on when a card is hidden, but a finished run has no joker in it. Put the real card in its place in time.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["jokers", "unordered groups", "same suit"],
    navigation: Navigation::Piles,
});
