use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun};
use crate::games::freecell::table::{Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("penelopes-web", "Penelope’s Web", None);

pub fn penelopes_web() -> Arc<GameSpec> {
    Table {
        build: ANY_SUIT,
        empty: EmptyAccepts::Rank(Rank::King),
        max_run: MaxRun::One,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, penelopes_web, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Beleaguered Castle where only Kings may fill a gap.",
        layout: "The first four columns hold seven open cards each and the other four hold six. The foundations are empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Do not clear a column before a King can move there.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move single cards only, never a run.",
            "Only a King fills an empty column.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["kings only", "single cards", "open information"],
    navigation: Navigation::Piles,
});
