use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
    Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const LIMITED: &str = "limited";

pub fn limited() -> Arc<GameSpec> {
    classic_stock_game(
        LIMITED,
        "Limited",
        (12, 3),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(LIMITED, limited, Metadata {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(12)), ..DesktopProfile::DEFAULT },
    name: "Limited",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down on the tableau in the same suit and build suited foundations.",
        layout: "Twelve columns of three open cards.",
        stock: "Draw one card at a time; the waste cannot be turned over.",
        tip: "Keep spare columns open to break apart short sequences.",
        objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
        moves: &[
            "Move one exposed card at a time; the destination card must be one rank higher and in the same suit.",
            "An empty column accepts any exposed single card.",
            "Only the top waste card can be played. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "foundation building"],
    navigation: Navigation::Piles,
});
