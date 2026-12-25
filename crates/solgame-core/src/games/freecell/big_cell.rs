use super::table::Table;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-cell", "Big Cell", None);

pub fn big_cell() -> Arc<GameSpec> {
    Table {
        max_run: MaxRun::Unlimited,
        ..Table::new(3, 13, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    big_cell,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FreeCell,
        rules: RuleText {
            summary: "Three decks and only four cells, but whole runs move freely.",
            layout: "Thirteen open columns hold twelve cards each. Four cells are empty.",
            tip: "An empty column is worth more than all four cells. Merge runs until you get one.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &[
            "three decks",
            "thirteen columns",
            "four cells",
            "all cards open",
        ],
        navigation: Navigation::Piles,
    },
);
