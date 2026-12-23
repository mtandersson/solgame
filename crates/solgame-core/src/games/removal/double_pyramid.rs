use std::sync::Arc;

use super::builders::{add_rows, finish, pairing, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-pyramid", "Double Pyramid", None);

pub fn double_pyramid() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        2,
        PairMatch::Sum(13),
        Supply::Waste {
            draw: 1,
            redeals: Redeals::Limited(2),
            open: true,
        },
        |zones| add_rows(zones, "pyramid", 9, (0, 1)),
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_pyramid, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pyramid with two decks and nine rows.",
        layout: "Forty-five open cards form a pyramid of nine rows. The other 59 cards are the stock.",
        tip: "Pairs within the pyramid are worth most. Use the stock for what they leave behind.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "sum 13", "two redeals"],
    navigation: Navigation::ExposedCards,
});
