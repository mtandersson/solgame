use std::sync::Arc;

use super::variant_builders::two_deck_staircase;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{EmptyAccepts, GameSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("steps", "Steps", None);
pub const STEPS: &str = IDENTITY.key;

pub fn steps() -> Arc<GameSpec> {
    two_deck_staircase(IDENTITY, 7, EmptyAccepts::Any)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, steps, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 230 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build eight foundations from a seven-column staircase and two decks.",
        layout: "The seven columns start with one through seven cards. Only the top card of each column is face up. The other 76 cards form the stock.",
        stock: "Draw one card at a time; when the stock runs out, recycle the waste once.",
        tip: "An empty column can hold any exposed card or valid run, so uncover short columns early.",
        objective: "Build eight foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            "Carry an exposed descending run in alternating colours, or play the top card of the waste.",
            "Any exposed card or valid run may fill a vacant column.",
            "Start an empty foundation with any Ace, then build up in that suit.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "one redeal", "open vacancies"],
    navigation: Navigation::Piles,
});
