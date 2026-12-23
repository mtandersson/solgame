use std::sync::Arc;

use super::grid_builders::{checked, grid};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    CompactionRule, CompactionTrigger, GameSpec, PairMatch, PairReach, SingleRemoval, ZoneRole,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("neighbour", "Neighbour", None);
pub const NEIGHBOUR: &str = IDENTITY.key;

pub fn neighbour() -> Arc<GameSpec> {
    let mut spec = grid(
        IDENTITY,
        25,
        5,
        PairMatch::Sum(13),
        PairReach::Neighbors { diagonal: true },
        SingleRemoval::Rank(Rank::King),
    );
    spec.compaction = Some(CompactionRule {
        to: ZoneRole::Tableau,
        trigger: CompactionTrigger::AfterRemoval,
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, neighbour, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FiveByFive),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Remove neighboring cards that add up to thirteen, or a King by itself.",
        layout: "The starting grid has twenty-five open cards across five rows, with twenty-seven in stock.",
        tip: "A lone King can change which cards touch, even when the stock has run out.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum thirteen", "neighbors", "automatic compaction"],
    navigation: Navigation::Piles,
});
