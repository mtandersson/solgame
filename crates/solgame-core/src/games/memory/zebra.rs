use std::sync::Arc;

use super::builders::{memory, DESKTOP};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("zebra", "Zebra", None);

pub fn zebra() -> Arc<GameSpec> {
    memory(IDENTITY, 1, None, 13, PairMatch::RankOtherColour)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    zebra,
    CatalogDetails {
        desktop: DESKTOP,
        family: Family::Memory,
        rules: RuleText {
            summary: "Find pairs from memory: the same rank, but one red and one black.",
            layout: "Fifty-two cards lie face down in four rows of thirteen.",
            tip: "Each card has two partners. Remember the colour as well as the rank.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["memory", "pairs", "red and black", "hidden cards"],
        navigation: Navigation::Piles,
    },
);
