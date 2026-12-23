use std::sync::Arc;

use super::variant_builders::single_use_reserves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("raglan", "Raglan", None);
pub const RAGLAN: &str = IDENTITY.key;

pub fn raglan() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    single_use_reserves(
        IDENTITY,
        9,
        6,
        vec![
            DealStep::RankToSuitPiles {
                role: Foundation,
                rank: Rank::Ace,
            },
            DealStep::Heights {
                role: Tableau,
                heights: vec![1, 2, 3, 4, 5, 6, 7, 7, 7],
                face_up_tail: 7,
            },
        ],
        ColourRule::Alternating,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, raglan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Build down on the tableau with a reserve that can only be used once.",
        layout: "Nine open columns of one through seven cards, then two more of seven. Six cards sit in single-card reserves. Aces start at home.",
        tip: "Use a reserve card only when it creates a useful destination or goes home.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one-way reserve", "foundation building"],
    navigation: Navigation::Piles,
});
