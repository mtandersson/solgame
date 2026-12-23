use std::sync::Arc;

use super::two_way::{finished, kind, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dorothy", "Dorothy", None);

pub fn dorothy() -> Arc<GameSpec> {
    finished(table(
        IDENTITY,
        1,
        Supply::Waste(1),
        [
            kind(1, Rank::Nine, RankStep::DescendingByTwo, 5).empty(),
            kind(1, Rank::Ten, RankStep::DescendingByTwo, 5).empty(),
            kind(1, Rank::Jack, RankStep::Ascending, 3).empty(),
        ],
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    dorothy,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Calculation,
        rules: RuleText {
            summary: "Odd cards, even cards and court cards each have foundations of their own.",
            layout: "All 52 cards are the stock, and twelve foundations start empty.",
            tip: "Every card has one place only, so play it as soon as it fits.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["one deck", "rank steps", "one redeal"],
        navigation: Navigation::Piles,
    },
);
