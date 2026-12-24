use super::builders::{thinned, CLOSES_UP, DESKTOP, LAYOUT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bayan", "Bayan", None);

pub fn bayan() -> Arc<GameSpec> {
    thinned(
        IDENTITY,
        Vec::new(),
        (PairMatch::RankOrSuit, PairReach::Apart(&[1, 3])),
        SingleRemoval::Never,
        52,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bayan, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Row,
    rules: RuleText {
        summary: "Accordion in which both matching cards leave the row.",
        layout: LAYOUT,
        objective: "Take away all 52 cards.",
        moves: &[
            "Take away two cards of the same rank or the same suit if they lie side by side, or with exactly two other cards between them.",
            CLOSES_UP,
        ],
        tip: "The number of cards in each suit falls by one or two each time. Do not leave a last card that has no partner.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one row", "rank or suit", "pairs"],
    navigation: Navigation::Piles,
});
