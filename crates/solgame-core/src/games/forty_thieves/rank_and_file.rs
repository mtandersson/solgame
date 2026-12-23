use std::sync::Arc;

use super::builders::emperor_family;
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{GameSpec, MaxRun};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rank-and-file", "Rank and File", None);
pub const RANK_AND_FILE: &str = IDENTITY.key;

pub fn rank_and_file() -> Arc<GameSpec> {
    emperor_family(IDENTITY, MaxRun::Unlimited)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rank_and_file, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Move packed runs between ten columns while uncovering the hidden cards.",
        layout: "Each column holds three face-down cards under one face-up card. Two decks supply eight empty foundations and 64 cards in the stock.",
        stock: "Draw one card onto the waste each time. The stock is used once.",
        tip: "A clear column can hold any properly ordered run, not just one starting with a King.",
        objective: "Complete all eight foundations from Ace through King in suit.",
        moves: &[
            "Build columns downward by one rank in alternating colours. Carry an exposed run if every card follows that order.",
            "Any single playable card or ordered run can fill a gap. Newly uncovered tableau cards turn face up.",
            "Play only the top waste card. Move cards to foundations singly, starting with an Ace and continuing in its suit.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colors", "group moves", "no redeal"],
    navigation: Navigation::Piles,
});
