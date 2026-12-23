use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SingleRemoval, SpecialGroup};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eighteens", "Eighteens", None);

pub fn eighteens() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        12,
        4,
        GroupRule {
            total: 18,
            highest_numeric: Rank::Ten,
            numeric_min: 3,
            numeric_max: 3,
            with_court: true,
            special: SpecialGroup::Never,
            one_suit: false,
        },
        SingleRemoval::Rank(Rank::Ace),
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eighteens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove a court card with three number cards that add up to eighteen.",
        layout: "Twelve open cards lie in three rows of four. The other 40 are the stock.",
        tip: "The 36 cards from Two to Ten are just enough for the twelve court cards. An Ace used in a set leaves you short, so take Aces alone.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["group selection", "sum 18", "automatic refill"],
    navigation: Navigation::Piles,
}).also_called(&["Ferris Wheel", "The Wheel"]);
