use std::sync::Arc;

use super::table::{Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE, FOUNDATIONS,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("somerset", "Somerset", None);
pub const SOMERSET: &str = IDENTITY.key;

pub fn somerset() -> Arc<GameSpec> {
    Table {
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, somerset, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "The whole deck lies open and nothing is left to draw.",
        layout: "All 52 cards lie open in ten columns: one to eight cards, then two more columns of eight.",
        stock: "There is no stock.",
        tip: "Empty the short columns on the left first. Every gap is worth more than a tidy run.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "An empty column takes any card.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["open tableau", "single cards", "no stock"],
    navigation: Navigation::Piles,
});
