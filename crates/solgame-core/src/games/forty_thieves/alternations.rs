use super::builders::interchange_family;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alternations", "Alternations", None);
pub const ALTERNATIONS: &str = IDENTITY.key;

pub fn alternations() -> Arc<GameSpec> {
    interchange_family(IDENTITY, Link::DOWN_ALTERNATING, EmptyAccepts::Any)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alternations, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 260 }),
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build eight foundations from two decks and seven partly hidden columns.",
        layout: "Seven columns receive seven cards each. Cards two, four and six are face down. The other 55 cards form the stock.",
        tip: "Free a hidden card by clearing the visible cards above it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating facing", "no redeal"],
})
.also_called(&["Alternation"]);
