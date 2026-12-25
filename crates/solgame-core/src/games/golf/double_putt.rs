use super::table::{Table, Target};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-putt", "Double Putt", None);

pub fn double_putt() -> Arc<GameSpec> {
    Table {
        decks: 2,
        columns: 9,
        height: 7,
        target: Target::Waste,
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_putt, CatalogDetails {
    desktop: DesktopProfile {
        activation: Activation::PlayOnClick,
        ..DesktopProfile::grid(Grid::StockLattice { fan_height: 400 })
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Double Golf in which King and Ace are neighbours.",
        layout: "Nine columns hold seven open cards each. One open card lies beside the stock of 40.",
        tip: "With eight cards of each rank, long runs are possible. Look several cards ahead before you turn the next one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "adjacent ranks", "wrapping"],
});
