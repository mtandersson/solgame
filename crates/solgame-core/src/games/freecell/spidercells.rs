use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{Finish, Table, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spidercells", "SpiderCells", None);

pub fn spidercells() -> Arc<GameSpec> {
    Table {
        onto: ALTERNATING,
        run: ALTERNATING,
        finish: Finish::Columns(ALTERNATING),
        cells: 4,
        ..Table::spider(1, freecell_columns())
    }
    .build(IDENTITY)
}

/// The eight open columns of FreeCell.
pub(super) fn freecell_columns() -> Vec<(u8, u8)> {
    [7, 7, 7, 7, 6, 6, 6, 6].map(|n| (n, n)).into()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spidercells, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell without foundations: sort the whole deck on the columns.",
        layout: "All 52 cards lie open in eight columns: four of seven cards and four of six. The four cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Every King has to end up at the head of a column. Low cards never leave the table, so put them where they are not in the way.",
        objective: "Sort the cards into four columns, each from King down to Ace in alternating colours.",
        moves: &[
            "Build columns down one rank at a time in alternating colours.",
            "Move any ordered run from one column to another, however long it is.",
            "An empty column takes any card or run.",
            "Each cell holds one card of any kind.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["no foundations", "free runs", "four cells"],
    navigation: Navigation::Piles,
});
