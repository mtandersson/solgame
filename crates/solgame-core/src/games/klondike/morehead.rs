use std::sync::Arc;

use super::table::{Feed, Table, OTHER_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("morehead", "Morehead", None);
pub const MOREHEAD: &str = IDENTITY.key;

pub fn morehead() -> Arc<GameSpec> {
    Table {
        onto: OTHER_SUIT,
        run: OTHER_SUIT,
        empty: EmptyAccepts::Any,
        max_run: MaxRun::OneWithEmptyBuffers,
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![1, 2, 3, 4, 5, 6, 7, 8, 8, 8],
            face_up_tail: 8,
        }],
        ..Table::new(1, 10, Feed::Nothing)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, morehead, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "An open deck where any suit but its own will do.",
        layout: "All 52 cards lie open in ten columns: one to eight cards, then two more columns of eight.",
        stock: "There is no stock.",
        tip: "Three of the four next cards fit, so compare them before you choose which column to open.",
        objective: FOUNDATIONS,
        moves: &[
            "Build down one rank at a time on a card of another suit.",
            "An empty column takes any card.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "different suits", "no stock"],
    navigation: Navigation::Piles,
});
