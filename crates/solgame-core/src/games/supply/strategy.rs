use super::waste_heaps::homes_last;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("strategy", "Strategy", None);

pub fn strategy() -> Arc<GameSpec> {
    homes_last(IDENTITY, 8)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, strategy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Lay out the whole deck on eight heaps before anything goes home.",
        layout: "The four Aces start the foundations. One open card lies beside the stock of 47, and eight heaps start empty.",
        tip: "Every card must have a place before you see the first one go home. Keep low cards on top, and give Kings heaps of their own.",
        moves: &[
            "Put the open card beside the stock on any heap, whatever its rank and suit.",
            "Cards never move from heap to heap.",
            "Nothing goes home until the last card of the stock lies on a heap. From then on the last card of each heap can go to its foundation.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["eight heaps", "same suit", "homes last"],
    navigation: Navigation::Piles,
});
