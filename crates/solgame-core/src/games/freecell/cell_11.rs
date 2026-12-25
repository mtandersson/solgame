use super::table::{columns_then_cells, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cell-11", "Cell 11", None);

pub fn cell_11() -> Arc<GameSpec> {
    let heights = [[12].as_slice(), &[13; 10], &[12]].concat();
    Table {
        deal: columns_then_cells(heights),
        ..Table::new(3, 12, 11)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cell_11, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with three decks and eleven cells, two of them already taken.",
        layout: "The two outer columns hold twelve open cards and the ten between them thirteen. Two of the eleven cells hold a card each.",
        tip: "With all those cells it is tempting to park cards. Free the two that are taken first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "twelve columns", "eleven cells", "all cards open"],
    navigation: Navigation::Piles,
});
