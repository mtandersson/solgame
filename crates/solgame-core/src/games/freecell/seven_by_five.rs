use std::sync::Arc;

use super::builders::build_with_layout;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE, FOUNDATIONS,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("seven-by-five", "Seven by Five", None);
pub const SEVEN_BY_FIVE: &str = IDENTITY.key;

pub fn seven_by_five() -> Arc<GameSpec> {
    build_with_layout(Profile::Classic, IDENTITY, 7, 5)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, seven_by_five, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 210 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Play with seven columns and five temporary cells.",
        layout: "Deal eight cards to each of the first three columns and seven to each of the remaining four. All are face up; five cells start empty.",
        stock: "All 52 cards are dealt at the start; there is no stock or waste.",
        tip: "Keep spaces available so you can carry longer sequences.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "Each free cell holds a single card. Any card may fill an empty column.",
            "Move a sequence only if you have enough empty cells and spare columns.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open information", "temporary cells"],
    navigation: Navigation::Piles,
});
