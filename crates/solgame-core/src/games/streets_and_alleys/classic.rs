use std::sync::Arc;

use super::builders::open_castle;
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{GameSpec, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("streets-and-alleys", "Streets and Alleys", None);
pub const STREETS_AND_ALLEYS: &str = IDENTITY.key;

pub fn streets_and_alleys() -> Arc<GameSpec> {
    open_castle(
        IDENTITY,
        &[7, 7, 7, 7, 6, 6, 6, 6],
        RankStep::Descending,
        SuitRule::Any,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, streets_and_alleys, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Castles,
    rules: RuleText {
        summary: "Build down by rank and move only one exposed card at a time.",
        layout: "Eight columns hold all 52 cards face up: seven in each of the first four, six in each of the last four. The four foundations start empty.",
        tip: "Free a column when you can; its empty space can hold any exposed card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "single card", "open tableau", "no stock"],
    navigation: Navigation::Piles,
});
