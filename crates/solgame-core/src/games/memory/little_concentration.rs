use super::builders::{memory, DESKTOP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("little-concentration", "Little Concentration", None);

pub fn little_concentration() -> Arc<GameSpec> {
    memory(
        IDENTITY,
        1,
        Some(vec![Suit::Spades, Suit::Hearts]),
        7,
        PairMatch::EqualRank,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    little_concentration,
    CatalogDetails {
        desktop: DESKTOP,
        family: Family::Memory,
        rules: RuleText {
            summary: "A short memory game with thirteen pairs, also good for children.",
            layout:
                "The spades and the hearts, twenty-six cards in all, lie face down in four rows.",
            tip: "Say the cards aloud when you turn them up. It helps you remember them.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["memory", "pairs", "short", "children", "hidden cards"],
        navigation: Navigation::Piles,
    },
);
