use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, MaxRun, RankStep};
use crate::games::freecell::table::{Table, SAME_SUIT, UP_SUITED_WRAP};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lasker", "Lasker", None);

pub fn lasker() -> Arc<GameSpec> {
    Table {
        build: Link {
            rank: RankStep::AdjacentWrap,
            ..SAME_SUIT
        },
        max_run: MaxRun::Unlimited,
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::SharedFoundationBase,
        ..Table::new(1, 10, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lasker, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Chessboard where whole runs move as one.",
        layout: "The first two columns hold six open cards each and the other eight hold five. All four foundations are empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Join runs in one direction. The foundations take them from one end only.",
        objective: "Build four suited foundations up from the rank you choose.",
        moves: &[
            "Build columns up or down one rank at a time in the same suit. King and Ace are neighbours.",
            "Move an ordered run of one suit as one, up or down.",
            "An empty column takes any single card or run.",
            "The first card home sets the starting rank for all four foundations. The Ace follows the King.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["selectable base", "suited runs", "up or down"],
    navigation: Navigation::Piles,
});
