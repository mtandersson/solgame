use std::sync::Arc;

use super::builders::{add_rows, finish, pairing, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("apophis", "Apophis", None);

pub fn apophis() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        1,
        PairMatch::Sum(13),
        Supply::Wastes {
            count: 3,
            redeals: 2,
        },
        |zones| add_rows(zones, "pyramid", 7, (0, 1)),
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, apophis, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pyramid with three wastes and two redeals.",
        layout: "Twenty-eight open cards form a pyramid of seven rows. The other 24 cards are the stock.",
        tip: "Look at the tops of all three wastes before you deal: two of them may match each other.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 13", "three wastes", "two redeals"],
    navigation: Navigation::ExposedCards,
});
