use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{hidden_then_open, Finish, Table, ANY_SUIT, ROWS};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("wake-robin-three-deck", "Wake-Robin Three Deck", None);

pub fn wake_robin_three_deck() -> Arc<GameSpec> {
    hidden_then_open(
        Table {
            run: ANY_SUIT,
            finish: Finish::Runs(ANY_SUIT),
            rows: Some(ROWS),
            ..Table::spider(3, vec![(4, 1); 13])
        }
        .spec(IDENTITY),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wake_robin_three_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Wake-Robin with three decks and thirteen columns.",
        layout: "Thirteen columns of four cards: hidden, open, hidden, open. The other 104 cards are the stock.",
        tip: "Eight rows come from the stock. Empty a column before each one and lay a King there afterwards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "three decks", "thirteen columns", "stock rows"],
    navigation: Navigation::Piles,
});
