use super::table::{with_deep_cell, Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("long-tail", "Long Tail", None);

pub fn long_tail() -> Arc<GameSpec> {
    let spec = Table {
        cells: 1,
        rows: Some(ROWS),
        ..Table::spider(1, vec![(1, 1); 5])
    }
    .spec(IDENTITY);
    with_deep_cell(spec, 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, long_tail, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Short Tail with one deck and five columns.",
        layout: "Five columns of one open card. The cell starts with two open cards, and the other 45 cards are the stock.",
        tip: "Nine rows are coming. Put cards of high rank in the cell first, since they are the last you miss.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one deep cell", "stock rows"],
    navigation: Navigation::Piles,
});
