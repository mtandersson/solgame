use super::gate::gate_posts;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-gate", "Little Gate", None);

pub fn little_gate() -> Arc<GameSpec> {
    gate_posts(IDENTITY, 4)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, little_gate, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Gate with only four columns.",
        layout: "Two reserves, the gate posts, hold five open cards each. Four columns between them start with one open card, and the other 38 cards are the stock.",
        tip: "With four columns every card you cannot place is a problem. Keep both colours open among the high cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two reserves", "automatic refill", "four columns"],
    navigation: Navigation::Piles,
});
