use std::sync::Arc;

use super::builders::packed_stock_rows;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nomad", "Nomad", None);
pub const NOMAD: &str = IDENTITY.key;

pub fn nomad() -> Arc<GameSpec> {
    packed_stock_rows(IDENTITY, 4, 4, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, nomad, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build alternating-colour runs and deal rows from the stock.",
        layout: "Eight columns each start with four open cards. A single-card cell starts empty. The other 72 cards form the stock.",
        tip: "Use the cell to set a card aside while uncovering the next useful rank.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "stock rows"],
    navigation: Navigation::Piles,
});
