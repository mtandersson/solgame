use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec};
use crate::games::freecell::table::{Table, ANY_SUIT, UP_SUITED_WRAP};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("selective-castle", "Selective Castle", None);

pub fn selective_castle() -> Arc<GameSpec> {
    Table {
        build: ANY_SUIT,
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::SharedFoundationBase,
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, selective_castle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Beleaguered Castle where you choose how the foundations begin.",
        layout: "The first four columns hold seven open cards each and the other four hold six. All four foundations are empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Look for a rank whose four cards lie near the ends before you play the first one home.",
        objective: "Build four suited foundations up from the rank you choose.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "An empty column takes any card. Runs move in one step when the empty columns could carry them card by card.",
            "The first card home sets the starting rank for all four foundations. The Ace follows the King.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["selectable base", "eight columns", "open information"],
    navigation: Navigation::Piles,
});
