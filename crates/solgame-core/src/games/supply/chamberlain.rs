use super::waste_heaps::{from_piles, UP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chamberlain", "Chamberlain", None);

pub fn chamberlain() -> Arc<GameSpec> {
    from_piles(IDENTITY, vec![13; 4], 3, UP)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chamberlain, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four open piles, three heaps, and foundations of any suits.",
        layout: "All cards lie open in four piles of 13. Three heaps and four foundations start empty.",
        tip: "Four cards can take the place of each other on the foundations. Dig for the nearest one, not for a suit.",
        moves: &[
            "The last card of each open pile can go to any heap, whatever its rank and suit, or to a foundation.",
            "The last card of a heap can only go to a foundation. Cards never return to the open piles.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open cards", "three heaps", "any suit"],
    navigation: Navigation::Piles,
});
