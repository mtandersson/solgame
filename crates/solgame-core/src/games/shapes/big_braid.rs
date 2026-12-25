use super::builders::{either_way, on_a_braid};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-braid", "Big Braid", None);

pub fn big_braid() -> Arc<GameSpec> {
    either_way(on_a_braid(IDENTITY, 3, 20), 3)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_braid, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Braid with three decks and twelve foundations.",
        layout: "Twenty open cards lie in a braid. One card lies in each of the four fields at the corners and in each of the eight helpers beside it. One more card starts the first foundation, and the other 123 are the stock.",
        objective: "The first card on a foundation gives the rank that all of them start on. Build in suit, and build all foundations the same way, up or down. The first card you put on another one decides which. Ace and King are neighbours.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "The end of the braid can go to a foundation. So can the cards in the fields and the helpers, and the top card of the waste.",
            "The four fields at the corners take the end of the braid as soon as they are empty.",
            "An empty helper takes the top card of the waste, and nothing else.",
        ],
        tip: "With three copies of each card there is less to lose. Keep a helper or two empty for the cards you need soon.",
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "reserve", "two redeals"],
    navigation: Navigation::Piles,
});
