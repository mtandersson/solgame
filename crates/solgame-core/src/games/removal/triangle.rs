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
        Supply::Wastes {
            count: 2,
            redeals: 0,
        },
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
        tip: "Every card in the triangle waits for the one at the tip. Match that one first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["sum 13", "upside down", "two wastes"],
    navigation: Navigation::ExposedCards,
});
