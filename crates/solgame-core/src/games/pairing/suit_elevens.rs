use std::sync::Arc;

use super::grid_builders::group_grid;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, GroupRule, SingleRemoval, SpecialGroup};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("suit-elevens", "Suit Elevens", None);

pub fn suit_elevens() -> Arc<GameSpec> {
    group_grid(
        IDENTITY,
        15,
        5,
        GroupRule {
            total: 11,
            highest_numeric: Rank::Ten,
            numeric_min: 2,
            numeric_max: 2,
            with_court: false,
            special: SpecialGroup::OneOfEach(&[Rank::Jack, Rank::Queen, Rank::King]),
            one_suit: true,
        },
        SingleRemoval::Never,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, suit_elevens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Elevens in suits: both cards of a pair, or all three court cards, must be of one suit.",
        layout: "Fifteen open cards lie in three rows of five. The other 37 are the stock.",
        tip: "Each card has only one partner in the deck, so no choice of yours can block another pair. Just look closely.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same suit", "sum 11", "automatic refill"],
    navigation: Navigation::Piles,
});
