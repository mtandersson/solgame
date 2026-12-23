use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, KINGS,
};
use crate::engine::{GameSpec, MaxRun, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("harp", "Harp", None);
pub const HARP: &str = IDENTITY.key;

pub fn harp() -> Arc<GameSpec> {
    Table {
        max_run: MaxRun::One,
        takeback: true,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(3),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, harp, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Two decks and three redeals, but cards only move one by one.",
        layout: "Nine columns hold one to nine cards, each with only its last card open. The other 59 cards are the stock.",
        stock: "Draw one card at a time to the waste. You can turn the waste over three times.",
        tip: "A long run on the table is stuck where it is. Build only where the cards below are not needed soon.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            KINGS,
            "Move single cards only, never a run.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "single cards", "three redeals"],
    navigation: Navigation::Piles,
});
