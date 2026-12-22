use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
    Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const MARIA: &str = "maria";

pub fn maria() -> Arc<GameSpec> {
    classic_stock_game(
        MARIA,
        "Maria",
        (9, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(MARIA, maria, Metadata {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
    name: "Maria",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down on the tableau of the opposite colour and build suited foundations.",
        layout: "Nine columns of four open cards.",
        stock: "Draw one card at a time; the waste cannot be turned over.",
        tip: "Spare columns let you move a linked stack when every card could make the trip separately.",
        objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
        moves: &[
            "Move one exposed card at a time; the destination card must be one rank higher and of the opposite colour.",
            "An empty column accepts any exposed single card.",
            "Only the top waste card can be played. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "foundation building"],
    navigation: Navigation::Piles,
});
