use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("six-by-four", "Six by Four", None);
pub const SIX_BY_FOUR: &str = IDENTITY.key;

pub fn six_by_four() -> Arc<GameSpec> {
    Table::new(1, 6, 4).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, six_by_four, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with two columns fewer.",
        layout: "All 52 cards lie open in six columns: nine cards in the first four and eight in the last two. The four cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Low cards lie deep here. Plan the way to all four Aces before the first move.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["six columns", "four cells", "open information"],
    navigation: Navigation::Piles,
});
