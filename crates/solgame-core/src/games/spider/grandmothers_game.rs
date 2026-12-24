use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{Table, ROWS};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("grandmothers-game", "Grandmother’s Game", None);

pub fn grandmothers_game() -> Arc<GameSpec> {
    Table {
        rows: Some(ROWS),
        ..Table::spider(2, vec![(6, 6); 10])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grandmothers_game, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "An open Spider whose rows can come at any time.",
        layout: "Ten columns of six open cards. The other 44 cards are the stock.",
        tip: "All sixty cards are in view, so plan the first empty column before you move anything.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "two decks", "stock rows"],
    navigation: Navigation::Piles,
});
