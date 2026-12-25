use super::table::{Table, Target};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-golf", "Double Golf", None);

pub fn double_golf() -> Arc<GameSpec> {
    Table {
        decks: 2,
        columns: 9,
        height: 7,
        target: Target::Waste,
        wraps: false,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_golf, CatalogDetails {
    desktop: DesktopProfile {
        activation: Activation::PlayOnClick,
        ..DesktopProfile::grid(Grid::StockLattice { fan_height: 400 })
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Golf with two decks and nine columns.",
        layout: "Nine columns hold seven open cards each. One open card lies beside the stock of 40.",
        tip: "A King ends a run, so use it when nothing else would go on. Queens and Twos are the only ways to and from the ends.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "adjacent ranks", "no wrapping"],
});
