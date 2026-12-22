use std::sync::Arc;

use super::builders::emperor_family;
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};

pub const RANK_AND_FILE: &str = "rank-and-file";

pub fn rank_and_file() -> Arc<GameSpec> {
    emperor_family(RANK_AND_FILE, "Rank and File", MaxRun::Unlimited)
}

pub(crate) const DEFINITION: Definition = Definition::new(RANK_AND_FILE, rank_and_file, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Rank and File",
    family: Family::Klondike,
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
