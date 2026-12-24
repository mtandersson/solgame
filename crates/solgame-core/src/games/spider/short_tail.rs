use crate::games::prelude::*;
use crate::games::spider::table::{with_deep_cell, Table, ROWS};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("short-tail", "Short Tail", None);

pub fn short_tail() -> Arc<GameSpec> {
    let spec = Table {
        cells: 1,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(1, 1); 8])
    }
    .spec(IDENTITY);
    with_deep_cell(spec, 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, short_tail, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Eight single cards and one cell that holds any number of cards.",
        layout: "Eight columns of one open card. The cell starts with two open cards, and the other 94 cards are the stock.",
        tip: "The cell gives its cards back in reverse order. Lay cards there that you need late.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "one deep cell", "stock rows"],
    navigation: Navigation::Piles,
});
