use std::sync::Arc;

use super::table::{all_open, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("genesis-plus", "Genesis Plus", None);

pub fn genesis_plus() -> Arc<GameSpec> {
    all_open(2).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, genesis_plus, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Genesis with two cells to put a card aside in.",
        layout: "Thirteen columns hold three open cards each, and thirteen more cards lie open above them. Two cells and the foundations start empty.",
        tip: "A card in a cell can only leave for a foundation, so put away one whose rank is about to come up.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["foundations in one order", "open cards", "two cells", "no stock"],
    navigation: Navigation::Piles,
});
