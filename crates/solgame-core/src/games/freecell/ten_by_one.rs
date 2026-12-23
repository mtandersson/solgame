use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ten-by-one", "Ten by One", None);
pub const TEN_BY_ONE: &str = IDENTITY.key;

pub fn ten_by_one() -> Arc<GameSpec> {
    Table::new(1, 10, 1).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ten_by_one, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Ten short columns and a single cell.",
        layout: "All 52 cards lie open in ten columns: six cards in the first two and five in the others. The only cell starts empty.",
        tip: "Let the empty columns do the work of the cells you lack.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one cell", "ten columns", "open information"],
    navigation: Navigation::Piles,
});
