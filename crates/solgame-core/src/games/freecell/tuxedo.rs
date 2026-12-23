use std::sync::Arc;

use super::table::{columns_then_cells, Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tuxedo", "Tuxedo", None);
pub const TUXEDO: &str = IDENTITY.key;

pub fn tuxedo() -> Arc<GameSpec> {
    Table {
        build: SAME_SUIT,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::Rank(Rank::King),
        deal: columns_then_cells(vec![8, 7, 7, 8, 7, 7, 8]),
        ..Table::new(1, 7, 7)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tuxedo, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Seven columns, seven cells, and suited runs of any length move freely.",
        layout: "All 52 cards lie open in seven columns: eight cards in the first, fourth and seventh, seven in the others. The seven cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Join suited runs whenever you can. Moving one costs no cells.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Carry an ordered run of one suit as one, however long it is and however few cells are empty.",
            "Only a King, or a run it leads, starts an empty column.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["same suit", "free runs", "seven cells"],
    navigation: Navigation::Piles,
});
