use std::sync::Arc;

use super::table::{all_open, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("genesis", "Genesis", None);

pub fn genesis() -> Arc<GameSpec> {
    all_open(0).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, genesis, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Choose the order of the ranks yourself, and bring all four suits home in it.",
        layout: "Thirteen columns hold three open cards each, and thirteen more cards lie open above them. The foundations start empty.",
        tip: "Look for a rank whose four cards are all free, and take that one first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations in one order", "open cards", "no stock"],
    navigation: Navigation::Piles,
});
