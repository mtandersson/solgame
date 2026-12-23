use std::sync::Arc;

use super::refill_pairs::refill_pairs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch, SingleRemoval};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("block-ten", "Block Ten", None);

pub fn block_ten() -> Arc<GameSpec> {
    refill_pairs(
        IDENTITY,
        9,
        |index| (index % 3, index / 3),
        PairMatch::SumOrHighPair {
            sum: 10,
            from: Rank::Jack,
        },
        SingleRemoval::Never,
        52 - 4,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, block_ten, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ThreeByThree), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove pairs that add up to ten and equal court cards, until only the Tens are left.",
        layout: "Nine open cards lie in three rows of three. The other 43 are the stock.",
        tip: "The four Tens stay in the grid for good and leave you with fewer and fewer places.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["pairs", "sum 10", "automatic refill"],
    navigation: Navigation::Piles,
});
