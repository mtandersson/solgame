use std::sync::Arc;

use super::builders::{add_triangle, finish, pairing, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triangle", "Triangle", None);

pub fn triangle() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        1,
        PairMatch::Sum(13),
        Supply::Wastes(2),
        |zones| add_triangle(zones, 7),
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pyramid upside down: one free card to begin with.",
        layout: "Twenty-eight open cards form a triangle that stands on its tip. The other 24 cards are the stock.",
        stock: "Deal one card to each of the two wastes. There is no redeal.",
        tip: "Every card in the triangle waits for the one at the tip. Match that one first.",
        objective: "Remove all 52 cards.",
        moves: &[
            "Remove two uncovered cards whose ranks add up to 13. Jack is 11 and Queen is 12.",
            "Remove an uncovered King by itself.",
            "The top cards of both wastes can be paired, also with each other.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["sum 13", "upside down", "two wastes"],
    navigation: Navigation::ExposedCards,
});
