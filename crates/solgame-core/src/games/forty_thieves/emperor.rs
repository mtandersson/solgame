use std::sync::Arc;

use super::builders::emperor_family;
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun};

pub const EMPEROR: &str = "emperor";

pub fn emperor() -> Arc<GameSpec> {
    emperor_family(EMPEROR, "Emperor", MaxRun::OneWithEmptyBuffers)
}

pub(crate) const DEFINITION: Definition = Definition::new(EMPEROR, emperor, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Emperor",
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build down in alternating colours, moving one card at a time.",
        layout: "Each of ten columns starts with three hidden cards below one exposed card. The 64 undealt cards become the stock.",
        stock: "Draw one card to the waste. There is no redeal.",
        tip: "Clear a column to make space for a single card of any rank.",
        objective: "Complete all eight foundations, from Ace to King in suit.",
        moves: &[
            "Play the top card of a tableau column or the waste. An exposed alternating run can be transferred as a shortcut if each extra card has a spare empty column.",
            "Build tableau columns down by one rank, alternating red and black; turn up newly uncovered cards.",
            "Start a foundation with an Ace and build it in suit. Either copy can start a separate foundation.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colors", "single cards", "no redeal"],
    navigation: Navigation::Piles,
});
