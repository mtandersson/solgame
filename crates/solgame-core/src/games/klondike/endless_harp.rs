use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, KINGS,
};
use crate::engine::{GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("endless-harp", "Endless Harp", None);
pub const ENDLESS_HARP: &str = IDENTITY.key;

pub fn endless_harp() -> Arc<GameSpec> {
    Table {
        takeback: true,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, endless_harp, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Ten columns and a stock you may turn over as often as you like.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. The other 49 cards are the stock.",
        stock: "Turn up to three cards to the waste and play the top one. Redeals are unlimited.",
        tip: "Playing one waste card shifts which cards the next pass shows. Plan a pass ahead.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            KINGS,
            "Carry an ordered open run as one.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
