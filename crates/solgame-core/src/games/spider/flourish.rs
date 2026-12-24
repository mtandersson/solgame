use super::sorting::{from_reserves, Reserves};
use super::table::ALTERNATING;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flourish", "Flourish", None);

pub fn flourish() -> Arc<GameSpec> {
    from_reserves(IDENTITY, 7, ALTERNATING, Reserves::Closed)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flourish, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Wave Motion with alternating colours and one column fewer.",
        layout: "Eight open reserves hold all the cards: seven in each of the first four, six in each of the others. The seven columns start empty.",
        tip: "Two cards fit on every card, so wait for the one that opens a reserve.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open reserves", "empty columns", "alternating colours", "sorted columns"],
    navigation: Navigation::Piles,
});
