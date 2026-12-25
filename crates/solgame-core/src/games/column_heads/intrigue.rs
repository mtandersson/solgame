use super::builders::{Heads, Homes};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("intrigue", "Intrigue", None);

pub fn intrigue() -> Arc<GameSpec> {
    Heads {
        homes: Homes::both_ways(None),
        waits: true,
        ..Heads::of(Rank::Queen)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, intrigue, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Every Queen starts a column. Build from the Sixes and the Fives at once.",
        layout: "One Queen starts the first of eight columns. The other 103 cards are the stock.",
        objective: "Build eight foundations up from Six to Jack. Build the other eight down from Five to Ace, with a King after the Ace. Suits do not matter. The Queens stay in their columns.",
        stock: "Deal one card at a time onto the last column. A Queen starts the next column. There is no redeal.",
        moves: &[
            "At any time, even between two deals, the last card of every column can go to a foundation.",
            "Once the stock is empty, a column with only its Queen takes any one card. Nothing else is built on the columns.",
            "Move one card at a time. The Queens never move.",
        ],
        tip: "A lone Queen is worth a lot at the end. Try to clear one column while you deal.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "both ways", "no redeal"],
    navigation: Navigation::Piles,
});
