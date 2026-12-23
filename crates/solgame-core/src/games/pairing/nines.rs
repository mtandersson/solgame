use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SingleRemoval, SpecialGroup};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nines", "Nines", None);

pub fn nines() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        9,
        3,
        GroupRule {
            total: 9,
            highest_numeric: Rank::Eight,
            numeric_min: 2,
            numeric_max: 2,
            with_court: false,
            special: SpecialGroup::OneOfEach(&[Rank::Ten, Rank::Jack, Rank::Queen, Rank::King]),
            one_suit: false,
        },
        SingleRemoval::Rank(Rank::Nine),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, nines, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove pairs that add up to nine, single Nines, and a Ten, Jack, Queen and King together.",
        layout: "Nine open cards lie in three rows of three. The other 43 are the stock.",
        tip: "Take the four high cards as soon as you can. They fill the grid quickly.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["group selection", "sum 9", "automatic refill"],
    navigation: Navigation::Piles,
});
