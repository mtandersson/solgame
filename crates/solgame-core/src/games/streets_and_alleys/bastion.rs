use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, RankStep};
use crate::games::freecell::table::{columns_then_cells, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bastion", "Bastion", None);

pub fn bastion() -> Arc<GameSpec> {
    Table {
        build: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        deal: columns_then_cells(vec![5; 10]),
        ..Table::new(1, 10, 2)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bastion, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Fortress with two cells that start full.",
        layout: "Ten columns hold five open cards each, and the last two cards fill the two cells.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Empty the two cells first. They are worth more than any single move.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns up or down one rank at a time in the same suit.",
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two cells", "same suit", "up or down"],
    navigation: Navigation::Piles,
});
