use std::sync::Arc;

use super::variant_builders::single_reserve_stack;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pitchfork", "Pitchfork", None);
pub const PITCHFORK: &str = IDENTITY.key;

pub fn pitchfork() -> Arc<GameSpec> {
    single_reserve_stack(IDENTITY, None)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pitchfork, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build down by alternating colour with one stacked reserve.",
        layout: "Nine open columns of 8, 8, 4, 2, 0, 2, 4, 8 and 8 cards. An eight-card reserve sits above them.",
        stock: "All cards start on the board; there is no stock.",
        tip: "Only the top reserve card can move.",
        objective: FOUNDATIONS,
        moves: &[
            "Move one card at a time onto the next higher card of the opposite colour or to an empty column.",
            "The reserve is one way: no card may be parked in it.",
            "Build up in suit from Ace. A foundation top can return to a legal column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["stacked reserve", "alternating colours"],
    navigation: Navigation::Piles,
});
