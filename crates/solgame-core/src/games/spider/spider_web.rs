use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spider-web", "Spider Web", None);

pub fn spider_web() -> Arc<GameSpec> {
    let columns = [vec![(4, 4); 3], vec![(3, 3); 4]].concat();
    Table {
        cells: 1,
        rows: Some(ROWS),
        ..Table::spider(1, columns)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spider_web, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spiderette with every card open and one free cell.",
        layout: "Seven open columns: four cards in each of the first three, three in each of the others. The cell starts empty, and the other 27 cards are the stock.",
        tip: "Empty the cell before you deal a row, for you will want it straight after.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "one cell", "stock rows"],
    navigation: Navigation::Piles,
});
