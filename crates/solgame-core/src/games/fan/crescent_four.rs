use std::sync::Arc;

use super::crescent::{turning, DESKTOP, LAYOUT};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("crescent-four", "Crescent Four", None);

pub fn crescent_four() -> Arc<GameSpec> {
    turning(IDENTITY, 4)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, crescent_four, CatalogDetails {
    desktop: DESKTOP,
    family: Family::Fans,
    rules: RuleText {
        summary: "Crescent with a fourth turn of the fans.",
        layout: LAYOUT,
        tip: "The fourth turn helps most late in the game, when the fans are short and every turn brings up cards you know well.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "open", "both directions", "four turns", "no stock"],
    navigation: Navigation::Piles,
});
