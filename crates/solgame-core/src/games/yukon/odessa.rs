use std::sync::Arc;

use super::builders::{checked, opening, renamed};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("odessa", "Odessa", None);
pub const ODESSA: &str = IDENTITY.key;

pub fn odessa() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), IDENTITY);
    spec.deal = vec![opening([
        (6, 3),
        (8, 5),
        (8, 5),
        (8, 5),
        (8, 5),
        (8, 5),
        (6, 3),
    ])];
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, odessa, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Uncover cards from a mirrored tableau by moving exposed tails in the same suit.",
        layout: "Each column starts with three hidden cards. The two outside columns have three open cards; each middle column has five.",
        tip: "Choose a move that clears the whole visible tail when you need the hidden card beneath it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "suit building", "mirrored opening"],
    navigation: Navigation::Piles,
});
