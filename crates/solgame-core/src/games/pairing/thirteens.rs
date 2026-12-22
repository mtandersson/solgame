use std::sync::Arc;

use super::refill_pairs::refill_pairs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameSpec, PairMatch, SingleRemoval};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thirteens", "Thirteens", None);
pub const THIRTEENS: &str = IDENTITY.key;

pub fn thirteens() -> Arc<GameSpec> {
    refill_pairs(
        IDENTITY,
        10,
        |index| (index, 1),
        PairMatch::Sum(13),
        SingleRemoval::Rank(Rank::King),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thirteens, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TenDiscard),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Make 13 with two cards, or remove a King by itself.",
        layout: "Ten slots start with a single open card each. The other 42 cards wait face down in the reserve.",
        stock: "The reserve replaces removed cards immediately; it is not drawn from by hand.",
        tip: "Ace counts as 1, Jack as 11 and Queen as 12. Suits do not affect a match.",
        objective: "Discard the entire deck.",
        moves: &[
            "Select two cards that add up to 13, or drag one onto the other.",
            "Click or activate a King to discard it on its own.",
            "Once the reserve is empty, vacated slots stay empty.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["pairs", "sum 13", "automatic refill"],
    navigation: Navigation::Piles,
});
