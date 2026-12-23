use std::sync::Arc;

use super::builders::{add_triangle, finish, pairing, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eleven-triangle", "Eleven Triangle", None);

pub fn eleven_triangle() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        1,
        PairMatch::SumOrHighPair(11),
        Supply::Wastes(2),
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
        stock: "Deal one card to each of the two wastes. There is no redeal.",
        tip: "Face cards need a twin. Count how many of a rank are left before you leave one behind.",
        objective: "Remove all 52 cards.",
        moves: &[
            "Remove two uncovered cards whose ranks add up to 11.",
            "Remove Jacks, Queens and Kings in pairs of the same rank.",
            "The top cards of both wastes can be paired, also with each other.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["sum 11", "upside down", "two wastes"],
    navigation: Navigation::ExposedCards,
});
