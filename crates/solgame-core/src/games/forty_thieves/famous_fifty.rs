use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
    Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const FAMOUS_FIFTY: &str = "famous-fifty";

pub fn famous_fifty() -> Arc<GameSpec> {
    classic_stock_game(
        FAMOUS_FIFTY,
        "Famous Fifty",
        (10, 5),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::One,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(
    FAMOUS_FIFTY,
    famous_fifty,
    Metadata {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(10)),
            ..DesktopProfile::DEFAULT
        },
        name: "Famous Fifty",
        family: Family::FreeCell,
        rules: RuleText {
            summary: "Build down with single cards and build eight suited foundations.",
            layout: "10 columns start with 5 open cards each; 54 cards remain in the stock.",
            stock: "Draw one card at a time; the waste cannot be turned over.",
            tip: "Keep an empty column available for a waste card that does not fit elsewhere.",
            objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
            moves: &[
                "Move a single card onto the next higher card of the same suit.",
                "Any single playable card fills a vacant column.",
                "Only the top waste card can be played. Foundation cards stay where they are.",
            ],
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "draw one", "foundation building"],
        navigation: Navigation::Piles,
    },
);
