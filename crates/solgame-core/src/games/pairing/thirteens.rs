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
        52,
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
        tip: "A King always goes, so take it when you want to see a new card without breaking up a pair.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["pairs", "sum 13", "automatic refill"],
    navigation: Navigation::Piles,
});
