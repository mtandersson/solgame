use std::sync::Arc;

use super::refill_pairs::refill_pairs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch, SingleRemoval};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("shuffle", "Shuffle", None);

pub fn shuffle() -> Arc<GameSpec> {
    refill_pairs(
        IDENTITY,
        8,
        |index| (2 + index % 4, index / 4),
        PairMatch::Next { round: true },
        SingleRemoval::Never,
        52,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, shuffle, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }), ..DesktopProfile::DEFAULT },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Remove every card in pairs of neighbouring ranks, with King and Ace as neighbours.",
        layout: "Eight open cards lie in two rows of four. The other 44 are the stock.",
        tip: "To clear the table, each rank must leave exactly twice with the rank above it and twice with the rank below.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["next rank", "pairs", "automatic refill"],
    navigation: Navigation::Piles,
});
