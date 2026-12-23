use std::sync::Arc;

use super::builders::packed_stock_rows;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gypsy", "Gypsy", None);
pub const GYPSY: &str = IDENTITY.key;

pub fn gypsy() -> Arc<GameSpec> {
    packed_stock_rows(IDENTITY, 3, 1, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gypsy, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build alternating-colour runs and deal rows from the stock.",
        layout: "Eight columns each start with two hidden and one exposed card. The other 80 cards form the stock.",
        tip: "Uncover cards and make vacancies before dealing another row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "stock rows"],
    navigation: Navigation::Piles,
});
