use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("small-triangle", "Small Triangle", None);

pub fn small_triangle() -> Arc<GameSpec> {
    Table {
        takeback: true,
        ..Table::new(1, 7, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, small_triangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike whose stock is dealt in rows.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        tip: "Play every useful move before you deal, since a row covers all seven columns.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["alternating colours", "stock rows", "staircase"],
    navigation: Navigation::Piles,
});
