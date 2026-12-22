use std::sync::Arc;

use super::builders::packed_stock_rows;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yeast-dough", "Yeast Dough", None);
pub const YEAST_DOUGH: &str = IDENTITY.key;

pub fn yeast_dough() -> Arc<GameSpec> {
    packed_stock_rows(IDENTITY, 3, 3, false)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yeast_dough, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build alternating-colour runs and deal rows from the stock.",
        layout: "Eight columns each start with three open cards. The other 80 cards form the stock.",
        stock: "Deal one open card to every column, even vacant ones. No redeal.",
        tip: "Uncover cards and make vacancies before dealing another row.",
        objective: "Build eight suited foundations from Ace through King.",
        moves: &[
            "Move a single card or alternating-colour descending run onto the next higher card of the opposite colour, or into a vacancy.",
            "Foundation tops can return to a legal column or move to the other foundation of their suit when accepted.",

        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "stock rows"],
    navigation: Navigation::Piles,
});
