use super::sorting::{from_reserves, Reserves};
use super::table::SAME_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wave-motion", "Wave Motion", None);

pub fn wave_motion() -> Arc<GameSpec> {
    from_reserves(IDENTITY, 8, SAME_SUIT, Reserves::Closed)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wave_motion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "All cards start in reserves, and the columns are yours to fill.",
        layout: "Eight open reserves hold all the cards: seven in each of the first four, six in each of the others. The eight columns start empty.",
        tip: "Every column you start costs a space. Dig in one or two reserves at a time.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open reserves", "empty columns", "same suit", "sorted columns"],
    navigation: Navigation::Piles,
});
