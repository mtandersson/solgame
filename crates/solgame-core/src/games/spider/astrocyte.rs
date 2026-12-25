use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("astrocyte", "Astrocyte", None);

pub fn astrocyte() -> Arc<GameSpec> {
    Table {
        cells: 4,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(8, 1); 8])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, astrocyte, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider on eight columns with four cells to help.",
        layout: "Eight columns have eight cards each, with only the last one open. Four cells start empty, and the other 40 cards are the stock.",
        tip: "Cards in the cells miss the next row. Take them down again before you deal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "four suits", "temporary cells", "complete runs"],
});
