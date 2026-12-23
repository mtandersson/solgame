use std::sync::Arc;

use super::variant_builders::single_use_reserves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{ColourRule, DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stonewall", "Stonewall", None);
pub const STONEWALL: &str = IDENTITY.key;

pub fn stonewall() -> Arc<GameSpec> {
    let deal = (0..6)
        .map(|row| DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: row % 2 == 1,
        })
        .collect();
    single_use_reserves(IDENTITY, 6, 16, deal, ColourRule::Alternating, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stonewall, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveRows), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build down on the tableau with a reserve that can only be used once.",
        layout: "Six columns of six cards, alternating face down and face up, plus sixteen open single-card reserves.",
        stock: "All cards start on the board; there is no stock.",
        tip: "Use a reserve card only when it creates a useful destination or goes home.",
        objective: FOUNDATIONS,
        moves: &[
            "Move a card or packed descending alternating-colour run onto the next higher card of the opposite colour. Turn newly exposed cards up.",
            "Any otherwise movable card or run can fill a vacant column; no card can return to a reserve spot.",
            "Build up in suit from Ace. A foundation top can return to a legal column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["one-way reserve", "foundation building"],
    navigation: Navigation::Piles,
});
