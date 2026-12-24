use std::sync::Arc;

use super::two_way::{finished, kind, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("idle-aces", "Idle Aces", None);

pub fn idle_aces() -> Arc<GameSpec> {
    finished(table(
        IDENTITY,
        2,
        Supply::Waste(2),
        [
            kind(1, Rank::King, RankStep::Descending, 13),
            kind(1, Rank::Two, RankStep::Ascending, 12),
            kind(1, Rank::Ace, RankStep::Ascending, 1).empty(),
        ],
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, idle_aces, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twos go up, Kings go down, and four Aces have places of their own.",
        layout: "One King and one Two of each suit start eight foundations. Four more wait for Aces. The other 96 cards are the stock.",
        tip: "An Ace fits in two places in the end. Let the one of its own take it unless the King’s foundation is down to its Two.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "no columns", "two redeals"],
    navigation: Navigation::Piles,
});
