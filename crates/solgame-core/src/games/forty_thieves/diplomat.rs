use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("diplomat", "Diplomat", None);
pub const DIPLOMAT: &str = IDENTITY.key;

pub fn diplomat() -> Arc<GameSpec> {
    classic_stock_game(
        IDENTITY,
        (8, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, diplomat, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCompact), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down on the tableau of any suit or colour and build suited foundations.",
        layout: "Eight columns of four open cards.",
        stock: "Draw one card at a time; the waste cannot be turned over.",
        tip: "Save a vacant column for a card that blocks a foundation play.",
        objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
        moves: &[
            "Move one exposed card at a time; the destination card must be one rank higher and of any suit or colour.",
            "An empty column accepts any exposed single card.",
            "Only the top waste card can be played. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "foundation building"],
    navigation: Navigation::Piles,
});
