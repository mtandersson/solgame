use super::builders::{either_way, on_a_braid};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("braid", "Braid", None);

pub fn braid() -> Arc<GameSpec> {
    either_way(on_a_braid(IDENTITY, 2, 20), 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, braid, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "A braid of twenty cards that is unwound from its end. You choose which way to build.",
        layout: "Twenty open cards lie in a braid. One card lies in each of the four fields at the corners and in each of the eight helpers beside it. One more card starts the first foundation, and the other 71 are the stock.",
        objective: "The first card on a foundation gives the rank that all of them start on. Build in suit, and build all foundations the same way, up or down. The first card you put on another one decides which. Ace and King are neighbours.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "The end of the braid can go to a foundation. So can the cards in the fields and the helpers, and the top card of the waste.",
            "The four fields at the corners take the end of the braid as soon as they are empty.",
            "An empty helper takes the top card of the waste, and nothing else.",
        ],
        tip: "Look at the end of the braid before you choose up or down. Those cards block everything above them.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "two redeals"],
    navigation: Navigation::Piles,
})
.also_called(&["Plait", "Pigtail"]);
