use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SingleRemoval, SpecialGroup};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tens", "Tens", None);
pub const TENS: &str = IDENTITY.key;

pub fn tens() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        13,
        5,
        GroupRule {
            total: 10,
            highest_numeric: Rank::Nine,
            numeric_min: 2,
            numeric_max: 2,
            with_court: false,
            special: SpecialGroup::SameRankFour(Rank::Ten),
            one_suit: false,
        },
        SingleRemoval::Never,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tens, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove pairs adding to ten or a quartet of the same high rank.",
        layout: "Thirteen open cards start on the grid, with thirty-nine in stock.",
        tip: "High cards leave only four at a time, so clear low cards to bring the rest of a rank into view.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["group selection", "arithmetic", "automatic refill"],
    navigation: Navigation::Piles,
});
