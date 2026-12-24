use std::sync::Arc;

use super::two_way::{finished, kind, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("boudoir", "Boudoir", None);

pub fn boudoir() -> Arc<GameSpec> {
    finished(table(
        IDENTITY,
        2,
        Supply::Waste(2),
        [
            kind(1, Rank::Queen, RankStep::Ascending, 1),
            kind(1, Rank::Jack, RankStep::Ascending, 1).empty(),
            kind(1, Rank::Ace, RankStep::Ascending, 13).empty(),
            kind(1, Rank::Ten, RankStep::DescendingWrap, 11).empty(),
        ],
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, boudoir, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four Queens hold court with four Jacks beside them, and three passes to fill the room.",
        layout: "One Queen of each suit lies on a place of its own. Four places wait for Jacks, and eight foundations start empty. The other 100 cards are the stock.",
        tip: "Play every card that fits, but remember that only one Jack of each suit can go on its own place.",
        objective: "In each suit, build one foundation up from Ace to King and one down from Ten past the Ace to the King. One Jack goes on a place of its own, beside the Queen.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "no columns", "two redeals"],
    navigation: Navigation::Piles,
});
