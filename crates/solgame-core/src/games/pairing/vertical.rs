use std::sync::Arc;

use super::top_pairs::{top_pairs, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("vertical", "Vertical", None);
pub const VERTICAL: &str = IDENTITY.key;

pub fn vertical() -> Arc<GameSpec> {
    top_pairs(IDENTITY, &[6, 6, 6, 7, 6, 6, 6], 7, Supply::OpenReserves(9))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, vertical, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 240 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear the table by removing equal ranks in pairs.",
        layout: "Seven open columns hold six cards each except the seven-card middle column. Nine single-card reserves are open.",
        stock: "Cards cannot be drawn or redealt by hand.",
        tip: "Pair cards to reveal the ranks buried deepest in the columns.",
        objective: "Remove all 52 cards in matching pairs.",
        moves: &[
            "Pair two equal ranks from exposed column ends or the reserves. Reserve cards never refill.",
            "Suits do not matter when two exposed ranks match.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal-rank pairs", "no manual draws"],
    navigation: Navigation::Piles,
});
