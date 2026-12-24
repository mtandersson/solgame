use std::sync::Arc;

use super::builders::{add_triangle, finish, pairing, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eleven-triangle", "Eleven Triangle", None);

pub fn eleven_triangle() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        1,
        PairMatch::SumOrHighPair {
            sum: 11,
            from: Rank::Jack,
        },
        Supply::Wastes {
            count: 2,
            redeals: 0,
        },
        |zones| add_triangle(zones, 7),
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eleven_triangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Triangle with pairs that add up to eleven.",
        layout: "Twenty-eight open cards form a triangle that stands on its tip. The other 24 cards are the stock.",
        tip: "Face cards need a twin. Count how many of a rank are left before you leave one behind.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["sum 11", "upside down", "two wastes"],
    navigation: Navigation::ExposedCards,
});
