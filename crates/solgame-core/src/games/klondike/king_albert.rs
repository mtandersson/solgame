use std::sync::Arc;

use super::variant_builders::single_use_reserves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{ColourRule, DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("king-albert", "King Albert", None);
pub const KING_ALBERT: &str = IDENTITY.key;

pub fn king_albert() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    single_use_reserves(
        IDENTITY,
        9,
        7,
        vec![DealStep::OpenStaircase(Tableau)],
        ColourRule::Alternating,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, king_albert, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build down on the tableau with a reserve that can only be used once.",
        layout: "Nine open columns of one through nine cards and seven single-card reserves.",
        stock: "All cards start on the board; there is no stock.",
        tip: "Use a reserve card only when it creates a useful destination or goes home.",
        objective: FOUNDATIONS,
        moves: &[
            "Move one card at a time onto the next higher card of the opposite colour.",
            "Any otherwise movable card or run can fill a vacant column; no card can return to a reserve spot.",
            "Build up in suit from Ace. A foundation top can return to a legal column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["one-way reserve", "foundation building"],
    navigation: Navigation::Piles,
}).also_called(&["Idiot’s Delight"]);
