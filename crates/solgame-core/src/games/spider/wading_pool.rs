use super::sorting::{from_reserves, Reserves};
use super::table::SAME_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("wading-pool", "Wading Pool", None);

pub fn wading_pool() -> Arc<GameSpec> {
    from_reserves(IDENTITY, 8, SAME_SUIT, Reserves::Singles)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, wading_pool, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Wave Motion with reserves that you can build on, one card at a time.",
        layout: "Eight open reserves hold all the cards: seven in each of the first four, six in each of the others. The eight columns start empty.",
        tip: "Build on a reserve that you mean to use last. Cards there are safe but slow to get back.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open reserves", "built reserves", "same suit", "sorted columns"],
    navigation: Navigation::Piles,
});
