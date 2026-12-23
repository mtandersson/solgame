use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::{equal, Feed, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("elba", "Elba", None);

pub fn elba() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 5, 1),
        ..Table::new(2, 10, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, elba, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Two-deck Klondike with a stock dealt in rows.",
        layout: "Ten columns hold five cards each, with only the last one open. The other 54 cards are the stock.",
        tip: "Turn up as many hidden cards as you can before the first row covers them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "stock rows", "kings only"],
    navigation: Navigation::Piles,
});
