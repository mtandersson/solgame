use super::builders::{either_way, on_a_braid};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("long-braid", "Long Braid", None);

pub fn long_braid() -> Arc<GameSpec> {
    either_way(on_a_braid(IDENTITY, 2, 24), 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, long_braid, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Braid with a braid of 24 cards.",
        layout: "Twenty-four open cards lie in a braid. One card lies in each of the four fields at the corners and in each of the eight helpers beside it. One more card starts the first foundation, and the other 67 are the stock.",
        objective: "The first card on a foundation gives the rank that all of them start on. Build in suit, and build all foundations the same way, up or down. The first card you put on another one decides which. Ace and King are neighbours.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "The end of the braid can go to a foundation. So can the cards in the fields and the helpers, and the top card of the waste.",
            "The four fields at the corners take the end of the braid as soon as they are empty.",
            "An empty helper takes the top card of the waste, and nothing else.",
        ],
        tip: "The four extra cards take longest to reach. See which ranks lie at the top before you choose up or down.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "two redeals"],
});
