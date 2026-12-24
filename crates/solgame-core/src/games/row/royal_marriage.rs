use super::builders::{thinned, CLOSES_UP, DESKTOP};
use crate::games::prelude::*;
use crate::{Card, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-marriage", "Royal Marriage", None);

pub fn royal_marriage() -> Arc<GameSpec> {
    let card = |rank, first| DealStep::CardToDeckEnd {
        card: Card {
            rank,
            suit: Suit::Hearts,
        },
        first,
    };
    let ends = vec![card(Rank::Queen, true), card(Rank::King, false)];
    thinned(
        IDENTITY,
        ends,
        (PairMatch::Stretch(StretchRule::Enclosed), PairReach::InRow),
        SingleRemoval::Enclosed,
        50,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_marriage, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Row,
    rules: RuleText {
        summary: "Bring the Queen and King of Hearts together by clearing the row between them.",
        layout: "All 52 cards lie open in one long row, which goes on from line to line. The Queen of Hearts is the first card and the King of Hearts the last. There is no stock.",
        objective: "Take away the 50 cards between the Queen and the King of Hearts.",
        moves: &[
            "Take away a card that lies between two cards of the same rank or the same suit.",
            "Take away two cards that lie side by side if the cards before and after them have the same rank or the same suit.",
            "Press a card to take it alone. For two cards, press the one and then the other. A card that can leave in both ways asks for a second press.",
            CLOSES_UP,
        ],
        tip: "Hearts near the ends are worth keeping: they match the Queen or the King and can clear the last cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one row", "rank or suit", "removal"],
    navigation: Navigation::Piles,
})
.also_called(&["Betrothal", "Coquette"]);
