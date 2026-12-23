use std::sync::Arc;

use super::table::{Finish, Table, KINGS_ONLY, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spidike", "Spidike", None);

pub fn spidike() -> Arc<GameSpec> {
    Table {
        empty: KINGS_ONLY,
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(1, (1..=7).map(|height| (height, 1)).collect())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spidike, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Half Spider, half Klondike.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        tip: "Groups move only in one suit. Before a row is dealt, join the suits you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one deck", "stock rows", "kings only"],
    navigation: Navigation::Piles,
});
