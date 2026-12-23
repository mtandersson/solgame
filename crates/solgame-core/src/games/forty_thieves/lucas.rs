use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lucas", "Lucas", None);
pub const LUCAS: &str = IDENTITY.key;

pub fn lucas() -> Arc<GameSpec> {
    classic_stock_game(
        IDENTITY,
        (13, 3),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::Unlimited,
        true,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lucas, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(13)), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down on the tableau in the same suit and build suited foundations.",
        layout: "Thirteen columns of three open cards; all eight Aces start at home.",
        stock: "Draw one card at a time; the waste can be turned over once.",
        tip: "The extra pass lets you revisit waste cards you could not place on the first pass.",
        objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
        moves: &[
            "Move a single card or a suited descending run onto a card one rank higher of the same suit.",
            "An empty column accepts any single card or legal run.",
            "Only the top waste card can be played. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "foundation building"],
    navigation: Navigation::Piles,
});
