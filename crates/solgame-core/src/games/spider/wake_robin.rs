use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{hidden_then_open, Finish, Table, ANY_SUIT, ROWS};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wake-robin", "Wake-Robin", None);

pub fn wake_robin() -> Arc<GameSpec> {
    hidden_then_open(
        Table {
            run: ANY_SUIT,
            finish: Finish::Runs(ANY_SUIT),
            rows: Some(ROWS),
            ..Table::spider(2, vec![(4, 1); 9])
        }
        .spec(IDENTITY),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wake_robin, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Trillium on nine columns, where suits do not matter.",
        layout: "Nine columns of four cards: hidden, open, hidden, open. The other 68 cards are the stock.",
        tip: "Any run moves, so every join is a good one. Turn up the hidden cards first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "two decks", "nine columns", "stock rows"],
    navigation: Navigation::Piles,
});
