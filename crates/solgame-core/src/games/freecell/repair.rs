use std::sync::Arc;

use super::table::{columns_then_cells, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("repair", "Repair", None);
pub const REPAIR: &str = IDENTITY.key;

pub fn repair() -> Arc<GameSpec> {
    Table {
        deal: columns_then_cells(vec![10; 10]),
        ..Table::new(2, 10, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, repair, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks of FreeCell that begin with all four cells full.",
        layout: "Ten columns hold ten open cards each. The last four cards fill the four cells.",
        tip: "First find a place for the cards in the cells. Without a free cell, only single cards move.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "filled cells", "four cells"],
    navigation: Navigation::Piles,
});
