use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("how-they-run", "How They Run", None);

pub fn how_they_run() -> Arc<GameSpec> {
    Table {
        cells: 2,
        ..Table::scorpion(1, [vec![(5, 5); 7], vec![(5, 2); 3]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, how_they_run, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Three Blind Mice with two cells that you can fill again.",
        layout: "Ten columns of five cards. The last three columns hide their bottom three cards; the rest are open. The two cells hold the last two cards.",
        tip: "Empty a cell as soon as its card fits, and you can use the cell for the rest of the game.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "two cells"],
    navigation: Navigation::Piles,
});
