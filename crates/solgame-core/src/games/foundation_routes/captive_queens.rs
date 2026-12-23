use std::sync::Arc;

use super::two_way::{finished, kind, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("captive-queens", "Captive Queens", None);

pub fn captive_queens() -> Arc<GameSpec> {
    finished(table(
        IDENTITY,
        1,
        Supply::Waste(2),
        [
            kind(1, Rank::Five, RankStep::DescendingWrap, 6).empty(),
            kind(1, Rank::Six, RankStep::Ascending, 6).empty(),
            kind(1, Rank::Queen, RankStep::Ascending, 1).empty(),
        ],
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, captive_queens, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Three times through the stock, with the four Queens in the middle of it all.",
        layout: "All 52 cards are the stock, and twelve foundations start empty.",
        tip: "There is hardly a choice to make, so play every card that fits. The waste keeps its order when you turn it over.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["one deck", "no columns", "two redeals"],
    navigation: Navigation::Piles,
}).also_called(&["Quadrille", "Captured Queens"]);
