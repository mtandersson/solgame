use std::sync::Arc;

use super::builders::{memory, DESKTOP};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "concentration-any-colour",
    "Concentration (Any Colour)",
    None,
);

pub fn concentration_any_colour() -> Arc<GameSpec> {
    memory(IDENTITY, 1, None, 13, PairMatch::EqualRank)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    concentration_any_colour,
    CatalogDetails {
        desktop: DESKTOP,
        family: Family::Memory,
        rules: RuleText {
            summary: "Find pairs from memory. Any two cards of the same rank will do.",
            layout: "Fifty-two cards lie face down in four rows of thirteen.",
            tip: "Each card has three partners, so a new card often goes with one you have seen.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["memory", "pairs", "same rank", "hidden cards"],
        navigation: Navigation::Piles,
    },
);
