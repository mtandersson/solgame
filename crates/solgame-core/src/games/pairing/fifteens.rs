use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SpecialGroup};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fifteens", "Fifteens", None);
pub const FIFTEENS: &str = IDENTITY.key;

pub fn fifteens() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        16,
        4,
        GroupRule {
            total: 15,
            highest_numeric: Rank::Nine,
            numeric_min: 2,
            numeric_max: 9,
            special: SpecialGroup::SameRankFour(Rank::Ten),
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fifteens, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove number-card groups adding to fifteen or a quartet of equal high cards.",
        layout: "Sixteen open cards start in a four-by-four grid, with thirty-six in stock.",
        stock: "The stock fills the exact spaces just cleared in reading order. There is no manual draw or redeal.",
        tip: "Click a card or press Space on it to toggle its selection. Press Esc to clear all marks.",
        objective: "Discard all fifty-two cards.",
        moves: &[
            "Choose any two to nine Ace-through-Nine cards adding to fifteen.",
            "Tens and court cards belong only in four-card sets of a single rank.",
            "Click the discard pile or press Enter to remove the selected group together.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["group selection", "arithmetic", "automatic refill"],
    navigation: Navigation::Piles,
});
