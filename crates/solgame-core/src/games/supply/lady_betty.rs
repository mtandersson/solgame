use std::sync::Arc;

use super::builders::{checked, suited};
use super::waste_heaps::heaps;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, RankStep};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lady-betty", "Lady Betty", None);

pub fn lady_betty() -> Arc<GameSpec> {
    checked(heaps(IDENTITY, 1, 6, suited(RankStep::Ascending)))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lady_betty, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Sir Tommy with six heaps and foundations in suit.",
        layout: "One open card lies beside the stock of 51. Six heaps and four foundations start empty.",
        tip: "Keep a heap for Kings and other high cards, and put low cards where little will cover them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["six heaps", "same suit", "no redeal"],
    navigation: Navigation::Piles,
});
