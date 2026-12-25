use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("open-spider", "Open Spider", None);

pub fn open_spider() -> Arc<GameSpec> {
    let columns = [6, 6, 6, 6, 5, 5, 5, 5, 5, 5].map(|height| (height, height));
    Table {
        rows: Some(ROWS),
        ..Table::spider(2, columns.into())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, open_spider, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with no hidden cards on the table.",
        layout: "Four columns have six open cards and six columns have five. The other 50 cards are the stock.",
        tip: "Nothing is hidden, so plan whole runs before the next row lands on them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "four suits", "complete runs"],
});
