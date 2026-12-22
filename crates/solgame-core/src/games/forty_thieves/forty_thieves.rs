use std::sync::Arc;

use super::builders::base;
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::GameSpec;

pub const FORTY_THIEVES: &str = "forty-thieves";

pub fn forty_thieves() -> Arc<GameSpec> {
    Arc::new(base())
}

pub(crate) const DEFINITION: Definition = Definition::new(FORTY_THIEVES, forty_thieves, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Forty Thieves",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Make room in ten columns and build eight foundations with two decks.",
        layout: "Deal four face-up cards to each of ten columns and leave the other 64 in the stock.",
        stock: "Turn one card onto the waste at a time; only its top card is playable and there are no redeals.",
        tip: "Keep a column open so you can rearrange blocked cards one at a time.",
        objective: "Move all 104 cards to the foundations.",
        moves: &[
            "Each column begins with four exposed cards.",
            "Move one card at a time, building downward in suit. Any card fits a gap.",
            "Draw one card to the waste. You cannot recycle the stock.",
            "Start each foundation with an Ace and build upward in that suit.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "same suit", "single card", "one pass"],
    navigation: Navigation::Piles,
});
