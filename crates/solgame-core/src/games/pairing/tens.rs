use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SpecialGroup};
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
            special: SpecialGroup::SameRankFour(Rank::Ten),
        },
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
        stock: "The stock fills the exact spaces just cleared in reading order. There is no manual draw or redeal.",
        tip: "Click a card or press Space on it to toggle its selection. Press Esc to clear all marks.",
        objective: "Discard all fifty-two cards.",
        moves: &[
            "Select two cards ranked Ace through Nine adding to ten.",
            "For tens and court cards, choose all four of one rank. Mixed ranks cannot form a quartet.",
            "Click the discard pile or press Enter to remove the selected group together.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["group selection", "arithmetic", "automatic refill"],
    navigation: Navigation::Piles,
});
