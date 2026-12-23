use std::sync::Arc;

use super::refill_pairs::refill_pairs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch, SingleRemoval};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simple-pairs", "Simple Pairs", None);
pub const SIMPLE_PAIRS: &str = IDENTITY.key;

pub fn simple_pairs() -> Arc<GameSpec> {
    refill_pairs(
        IDENTITY,
        9,
        |index| (index % 3, index / 3),
        PairMatch::EqualRank,
        SingleRemoval::Never,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simple_pairs, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ThreeByThree),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Find two cards of the same rank anywhere in the nine-card grid.",
        layout: "Nine cards start face up, one in each slot. The other 43 form the replacement stock.",
        stock: "The stock fills the empty slots immediately after each pair. It cannot be drawn from manually.",
        tip: "Suits and distance do not matter. Look at all nine cards before giving up.",
        objective: "Discard all 52 cards in pairs.",
        moves: &[
            "Select any two exposed cards with the same rank to discard them.",
            "Every card needs a partner, including a King.",
            "Vacated slots stay empty once their replacements run out.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["jamestown", "same rank", "pair matching", "automatic refill"],
    navigation: Navigation::Piles,
});
