use super::builders::three_columns;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("knockout", "Knockout", None);

pub fn knockout() -> Arc<GameSpec> {
    three_columns(IDENTITY, Suit::Clubs, true).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, knockout, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Find the eight clubs among the rows of three before the shuffles run out.",
        layout: "The deck has 32 cards, from the Seven up to the Ace. Three open cards start three columns, and the others are the stock.",
        objective: "Bring all eight clubs to the foundation.",
        stock: "Press the stock to deal an open card on each column, four times. The next press shuffles all cards that are left and deals a new first row. You can do that twice.",
        moves: &[
            "The top card of a column can go to the foundation if it is a club. A new card from the stock takes its place at once.",
            "Nothing else moves.",
        ],
        tip: "There is nothing to plan. Take every club you see, because each one also brings a new card.",
    },
    difficulty: Difficulty::Hard,
    tags: &["32 cards", "one suit", "quick", "luck"],
    navigation: Navigation::Piles,
})
.also_called(&["Hope Deferred"]);
