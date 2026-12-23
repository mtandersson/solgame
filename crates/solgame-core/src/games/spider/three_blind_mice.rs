use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("three-blind-mice", "Three Blind Mice", None);

pub fn three_blind_mice() -> Arc<GameSpec> {
    Table {
        reserves: 2,
        ..Table::scorpion(1, [vec![(5, 5); 7], vec![(5, 2); 3]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_blind_mice, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Ten short Scorpion columns and two cards in reserve.",
        layout: "Ten columns of five cards. The last three columns hide their bottom three cards; the rest are open. Two more open cards lie in reserve.",
        tip: "The nine hidden cards lie in three columns. Work on those before anything else.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["unordered groups", "same suit", "reserve"],
    navigation: Navigation::Piles,
});
