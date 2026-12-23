use std::sync::Arc;

use super::two_way::{finished, kind, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("contradance", "Contradance", None);

pub fn contradance() -> Arc<GameSpec> {
    finished(table(
        IDENTITY,
        2,
        Supply::Waste(1),
        [
            kind(2, Rank::Five, RankStep::DescendingWrap, 6).empty(),
            kind(2, Rank::Six, RankStep::Ascending, 7).empty(),
        ],
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, contradance, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Captive Queens with two decks and only two rounds. It is seldom won.",
        layout: "All 104 cards are the stock, and sixteen foundations start empty.",
        tip: "Play every card that fits. Equal cards are worth the same, so it does not matter which of two foundations you choose.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "no columns", "one redeal"],
    navigation: Navigation::Piles,
}).also_called(&["Cotillion"]);
