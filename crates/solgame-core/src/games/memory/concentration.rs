use std::sync::Arc;

use super::builders::{memory, DESKTOP};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("concentration", "Concentration", None);

pub fn concentration() -> Arc<GameSpec> {
    memory(IDENTITY, 1, None, 13, PairMatch::RankAndColour)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    concentration,
    CatalogDetails {
        desktop: DESKTOP,
        family: Family::Memory,
        rules: RuleText {
            summary: "Turn up two cards at a time and find all twenty-six pairs from memory.",
            layout: "Fifty-two cards lie face down in four rows of thirteen.",
            tip: "Turn up a card you do not know first. If you have seen its partner, you can go straight to it.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["memory", "pairs", "pelmanism", "hidden cards"],
        navigation: Navigation::Piles,
    },
);
