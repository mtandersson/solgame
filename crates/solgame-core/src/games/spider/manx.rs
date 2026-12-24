use super::table::{Finish, Table, ANY_SUIT, ROUND, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("manx", "Manx", None);

pub fn manx() -> Arc<GameSpec> {
    Table {
        onto: ROUND,
        run: ROUND,
        finish: Finish::Runs(ANY_SUIT),
        cells: 1,
        rows: Some(ROWS),
        ..Table::spider(1, vec![(1, 1); 4])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, manx, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Tabby Cat with a cell for one card only.",
        layout: "Four columns of one open card. The cell starts empty, and the other 48 cards are the stock.",
        tip: "Suits never matter. Before you deal, see that the next row cannot bury a run you were about to join.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "king on ace", "one cell", "stock rows"],
    navigation: Navigation::Piles,
});
