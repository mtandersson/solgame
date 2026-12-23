use std::sync::Arc;

use super::refill_pairs::refill_pairs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch, SingleRemoval};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("neptune", "Neptune", None);

pub fn neptune() -> Arc<GameSpec> {
    refill_pairs(
        IDENTITY,
        8,
        |index| (2 + index % 4, index / 4),
        PairMatch::Next { round: false },
        SingleRemoval::Never,
        52 - 4,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    neptune,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Pairs,
        rules: RuleText {
            summary: "Remove pairs of neighbouring ranks until only four cards are left.",
            layout: "Eight open cards lie in two rows of four. The other 44 are the stock.",
            tip: "Aces go only with Twos and Kings only with Queens, so save partners for them.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["next rank", "pairs", "automatic refill"],
        navigation: Navigation::Piles,
    },
);
