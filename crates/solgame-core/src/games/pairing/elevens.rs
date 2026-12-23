use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SingleRemoval, SpecialGroup};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("elevens", "Elevens", None);
pub const ELEVENS: &str = IDENTITY.key;

pub fn elevens() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        9,
        3,
        GroupRule {
            total: 11,
            highest_numeric: Rank::Ten,
            numeric_min: 2,
            numeric_max: 2,
            with_court: false,
            special: SpecialGroup::OneOfEach(&[Rank::Jack, Rank::Queen, Rank::King]),
            one_suit: false,
        },
        SingleRemoval::Never,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, elevens, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove pairs adding to eleven or a Jack, Queen and King together.",
        layout: "Nine open cards begin in a three-by-three grid, with forty-three in stock.",
        tip: "Jacks, Queens and Kings leave only three at a time. Take a set early, before they fill the grid.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["group selection", "arithmetic", "automatic refill"],
    navigation: Navigation::Piles,
});
