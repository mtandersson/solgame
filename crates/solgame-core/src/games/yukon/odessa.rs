use std::sync::Arc;

use super::builders::{checked, opening, renamed};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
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
    family: Family::Klondike,
    rules: RuleText {
        summary: "Uncover cards from a mirrored tableau by moving exposed tails in the same suit.",
        layout: "Each column starts with three hidden cards. The two outside columns have three open cards; each middle column has five.",
        stock: "There is no stock or redeal.",
        tip: "Choose a move that clears the whole visible tail when you need the hidden card beneath it.",
        objective: FOUNDATIONS,
        moves: &[
            "A fully face-up tail can travel even when its own cards are out of sequence.",
            "The tail's bottom card must sit one rank below a card of its own suit, or be a King to fill a gap.",
            "Only a top card can go home. Home cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "suit building", "mirrored opening"],
    navigation: Navigation::Piles,
});
