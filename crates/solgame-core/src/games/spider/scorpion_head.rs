use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scorpion-head", "Scorpion Head", None);

pub fn scorpion_head() -> Arc<GameSpec> {
    Table {
        cells: 4,
        ..Table::scorpion(1, [vec![(8, 8); 3], vec![(7, 3); 4]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scorpion_head, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with four free cells in place of the stock.",
        layout: "The first three columns hold eight open cards. The other four hold seven, with the bottom four hidden. The four cells start empty.",
        tip: "Use the cells to lift the few cards that lie on top of a hidden one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "four cells"],
    navigation: Navigation::Piles,
});
