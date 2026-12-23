use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("four-by-ten", "Four by Ten", None);
pub const FOUR_BY_TEN: &str = IDENTITY.key;

pub fn four_by_ten() -> Arc<GameSpec> {
    Table::new(1, 4, 10).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, four_by_ten, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Four tall columns and as many as ten cells.",
        layout: "All 52 cards lie open in four columns of thirteen. The ten cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Ten cells fill up sooner than you think. Clear one whole column before you dig in the next.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four columns", "ten cells", "open information"],
    navigation: Navigation::Piles,
});
