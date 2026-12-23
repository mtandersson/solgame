use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("freecell-duplex", "FreeCell Duplex", None);
pub const FREECELL_DUPLEX: &str = IDENTITY.key;

pub fn freecell_duplex() -> Arc<GameSpec> {
    Table::new(2, 12, 8).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freecell_duplex, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks on twelve columns, with a full row of eight cells.",
        layout: "All 104 cards lie open in twelve columns: nine cards in the first eight and eight in the last four. The eight cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "The last four columns are the shortest. Clear one of them first.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "twelve columns", "eight cells"],
    navigation: Navigation::Piles,
});
