use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SpecialGroup};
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
            special: SpecialGroup::DistinctThree([Rank::Jack, Rank::Queen, Rank::King]),
        },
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
        stock: "The stock fills the exact spaces just cleared in reading order. There is no manual draw or redeal.",
        tip: "Click a card or press Space on it to toggle its selection. Press Esc to clear all marks.",
        objective: "Discard all fifty-two cards.",
        moves: &[
            "Select two number cards adding to eleven. Ace counts as one; the largest number card is ten.",
            "Instead choose one Jack, one Queen and one King of any suits.",
            "Click the discard pile or press Enter to remove the selected group together.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["group selection", "arithmetic", "automatic refill"],
    navigation: Navigation::Piles,
});
