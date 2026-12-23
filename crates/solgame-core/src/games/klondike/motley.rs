use std::sync::Arc;

use super::table::{Feed, Table, OTHER_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS, KINGS,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("motley", "Motley", None);
pub const MOTLEY: &str = IDENTITY.key;

pub fn motley() -> Arc<GameSpec> {
    Table {
        onto: OTHER_SUIT,
        run: OTHER_SUIT,
        takeback: true,
        ..Table::new(
            1,
            7,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, motley, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build on any other suit, with two passes three cards at a time.",
        layout: "Seven columns hold one to seven cards, each with only its last card open. The other 24 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. The waste can be turned over once.",
        tip: "Many cards fit, so prefer the move that turns up a hidden card.",
        objective: FOUNDATIONS,
        moves: &[
            "Build down one rank at a time on a card of another suit.",
            KINGS,
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["different suits", "draw three", "one redeal"],
    navigation: Navigation::Piles,
});
