use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pantagruel", "Pantagruel", None);
pub const PANTAGRUEL: &str = IDENTITY.key;

pub fn pantagruel() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        takeback: true,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pantagruel, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Clear two decks in one pass, with any card welcome in a gap.",
        layout: "Nine columns hold one to nine cards, each with only its last card open. The other 59 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "With a single pass, a buried waste card may be out of reach for long. Play it to a column while you can.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            "An empty column takes any single card or movable run.",
            "Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "single pass"],
    navigation: Navigation::Piles,
});
