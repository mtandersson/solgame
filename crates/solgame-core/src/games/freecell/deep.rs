use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("deep", "Deep", None);

pub fn deep() -> Arc<GameSpec> {
    Table {
        max_run: MaxRun::Unlimited,
        ..Table::new(2, 8, 8)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, deep, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks in only eight deep columns, with eight cells and free runs.",
        layout: "Eight open columns hold thirteen cards each. Eight cells are empty.",
        tip: "Runs move however few cells are free, so fill the cells with cards that no run can take.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "eight columns", "eight cells", "all cards open"],
    navigation: Navigation::Piles,
});
