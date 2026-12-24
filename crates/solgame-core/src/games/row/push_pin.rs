use super::builders::{thinned, CLOSES_UP, DESKTOP, LAYOUT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("push-pin", "Push Pin", None);

pub fn push_pin() -> Arc<GameSpec> {
    thinned(
        IDENTITY,
        Vec::new(),
        (PairMatch::Stretch(StretchRule::Enclosed), PairReach::InRow),
        SingleRemoval::Enclosed,
        50,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, push_pin, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Row,
    rules: RuleText {
        summary: "Squeeze cards out of a row from between two that match.",
        layout: LAYOUT,
        objective: "Take away 50 cards, so that only the first and the last one are left.",
        moves: &[
            "Take away a card that lies between two cards of the same rank or the same suit.",
            "Take away two cards that lie side by side if the cards before and after them have the same rank or the same suit.",
            "Press a card to take it alone. For two cards, press the one and then the other. A card that can leave in both ways asks for a second press.",
            CLOSES_UP,
        ],
        tip: "Two cards of one suit with one or two others between them clear the way for each other. Look what meets afterwards before you choose.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one row", "rank or suit", "removal"],
    navigation: Navigation::Piles,
});
