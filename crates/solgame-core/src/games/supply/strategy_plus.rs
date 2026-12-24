use super::waste_heaps::homes_last;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("strategy-plus", "Strategy +", None);

pub fn strategy_plus() -> Arc<GameSpec> {
    homes_last(IDENTITY, 6)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, strategy_plus, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Strategy with only six heaps.",
        layout: "The four Aces start the foundations. One open card lies beside the stock of 47, and six heaps start empty.",
        tip: "Start new heaps with high cards and build down on them where you can, in any suits.",
        moves: &[
            "Put the open card beside the stock on any heap, whatever its rank and suit.",
            "Cards never move from heap to heap.",
            "Nothing goes home until the last card of the stock lies on a heap. From then on the last card of each heap can go to its foundation.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["six heaps", "same suit", "homes last"],
    navigation: Navigation::Piles,
});
