use std::sync::Arc;

use super::table::{Table, SAME_SUIT};
use super::two_way_homes::{finish, table, with_stock};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Link, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cicely", "Cicely", None);

pub fn cicely() -> Arc<GameSpec> {
    let cells = DealStep::OneEach {
        role: ZoneRole::Cell,
        face_up: true,
    };
    let table = Table {
        build: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        ..table(8)
    };
    finish(with_stock(table, IDENTITY, cells))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cicely, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks, eight cells, and homes that build both up and down.",
        layout: "Each of the eight cells starts with one card, and eight open columns hold four cards each. The other 64 cards are the stock.",
        tip: "A long run in suit goes home from either end. Before you deal, use the runs you have: the new cards bury them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "stock", "up and down", "eight cells"],
    navigation: Navigation::Piles,
});
