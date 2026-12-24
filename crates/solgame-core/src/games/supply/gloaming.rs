use super::builders::suited;
use super::waste_heaps::from_piles;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("gloaming", "Gloaming", None);

pub fn gloaming() -> Arc<GameSpec> {
    from_piles(IDENTITY, vec![18, 17, 17], 5, suited(RankStep::Ascending))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, gloaming, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Empty three long open piles over five heaps.",
        layout: "All cards lie open in three piles of 18, 17 and 17. Five heaps and four foundations start empty.",
        tip: "You can see every card, so plan the whole way: choose the pile to dig in by where the next low cards lie.",
        moves: &[
            "The last card of each open pile can go to any heap, whatever its rank and suit, or to its foundation.",
            "The last card of a heap can only go to a foundation. Cards never return to the open piles.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["open cards", "five heaps", "same suit"],
    navigation: Navigation::Piles,
});
