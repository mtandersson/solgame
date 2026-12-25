use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("two-cell", "Two Cell", None);

pub fn two_cell() -> Arc<GameSpec> {
    Table::new(1, 8, 2).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, two_cell, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 340 }),
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with only two cells.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. The two cells start empty.",
        tip: "Use a cell only when you already see how to empty it again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two cells", "eight columns", "open information"],
});
