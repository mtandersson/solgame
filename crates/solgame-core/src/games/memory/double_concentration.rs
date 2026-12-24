use std::sync::Arc;

use super::builders::{memory, DESKTOP};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-concentration", "Double Concentration", None);

pub fn double_concentration() -> Arc<GameSpec> {
    memory(IDENTITY, 2, None, 13, PairMatch::SameCard)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    double_concentration,
    CatalogDetails {
        desktop: DESKTOP,
        family: Family::Memory,
        rules: RuleText {
            summary: "Find the twin of every card in two full decks.",
            layout: "Two decks lie face down in eight rows of thirteen.",
            tip: "Work through one part of the table at a time, so that you have fewer places to remember.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["memory", "pairs", "two decks", "identical cards", "hidden cards"],
        navigation: Navigation::Piles,
    },
);
