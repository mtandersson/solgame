use std::sync::Arc;

use super::table::{Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bakers-two-deck", "Baker’s Two-Deck", None);
pub const BAKERS_TWO_DECK: &str = IDENTITY.key;

pub fn bakers_two_deck() -> Arc<GameSpec> {
    Table {
        build: SAME_SUIT,
        ..Table::new(2, 10, 8)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers_two_deck, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Baker’s Game with two decks, ten columns and eight cells.",
        layout: "All 104 cards lie open: eleven in each of the first four columns and ten in the other six. The eight cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "With two of every card, a buried one may have a twin that is easier to reach.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "same suit", "eight cells"],
    navigation: Navigation::Piles,
});
