use super::sorting::{from_reserves, Reserves};
use super::table::SAME_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flow", "Flow", None);

pub fn flow() -> Arc<GameSpec> {
    from_reserves(IDENTITY, 8, SAME_SUIT, Reserves::Runs)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flow, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Wave Motion where runs flow between the reserves too.",
        layout: "Eight open reserves hold all the cards: seven in each of the first four, six in each of the others. The eight columns start empty.",
        tip: "Empty a reserve early. It works as one more space for the rest of the game.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open reserves", "built reserves", "same suit", "sorted columns"],
    navigation: Navigation::Piles,
});
