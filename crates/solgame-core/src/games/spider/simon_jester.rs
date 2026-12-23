use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simon-jester", "Simon Jester", None);

pub fn simon_jester() -> Arc<GameSpec> {
    Table::spider(
        2,
        [13].into_iter()
            .chain((1..=13).rev())
            .map(|height| (height, height))
            .collect(),
    )
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simon_jester, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Simple Simon with two decks and fourteen columns.",
        layout: "All 104 cards lie open. The first two columns hold thirteen cards, and each column after that holds one card less, down to a single card.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Empty the short columns on the right first. They are your room to work.",
        objective: "Complete eight runs from King down to Ace, each in a single suit.",
        moves: &[
            "Place a card on any card one rank higher, whatever the suits.",
            "Move one card, or an open descending group of one suit.",
            "Any card or movable group may start an empty column.",
            "A full run from King to Ace in one suit goes home by itself.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["open tableau", "two decks", "no stock"],
    navigation: Navigation::Piles,
});
