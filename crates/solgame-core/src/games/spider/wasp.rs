use std::sync::Arc;

use super::table::{Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wasp", "Wasp", None);

pub fn wasp() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        rows: Some(ROWS),
        ..Table::scorpion(1, [vec![(7, 4); 4], vec![(7, 7); 3]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wasp, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with gaps that take any card.",
        layout: "Seven columns of seven cards. The first four hide their bottom three cards; the rest are open. Three cards are left as the stock.",
        tip: "Use a gap to lift a card off the one you need, then fill it again on purpose.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["unordered groups", "same suit", "any card in gaps"],
    navigation: Navigation::Piles,
});
