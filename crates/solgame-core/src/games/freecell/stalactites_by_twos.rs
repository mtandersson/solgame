use std::sync::Arc;

use super::stalactites::{build, LAYOUT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankAdvance, RankStep};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("stalactites-by-twos", "Stalactites by Twos", None);

pub fn stalactites_by_twos() -> Arc<GameSpec> {
    build(IDENTITY, RankStep::Advance(RankAdvance::Two))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stalactites_by_twos, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Stalactites with foundations that skip every other rank.",
        layout: LAYOUT,
        tip: "Every foundation passes through all thirteen ranks, first those of one kind, odd or even, and then the others.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "two cells", "no building", "by twos"],
    navigation: Navigation::Piles,
});
