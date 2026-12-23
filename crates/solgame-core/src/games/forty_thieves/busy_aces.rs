use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("busy-aces", "Busy Aces", None);
pub const BUSY_ACES: &str = IDENTITY.key;

pub fn busy_aces() -> Arc<GameSpec> {
    classic_stock_game(
        IDENTITY,
        (12, 1),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::One,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    busy_aces,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(12)),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Build down with single cards and build eight suited foundations.",
            layout: "12 columns start with 1 open card each; 92 cards remain in the stock.",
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
