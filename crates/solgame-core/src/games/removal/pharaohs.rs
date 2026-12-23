use std::sync::Arc;

use super::builders::{add_rows, finish, pairing, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, PairMatch};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pharaohs", "Pharaohs", None);

pub fn pharaohs() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        1,
        PairMatch::Sum(13),
        Supply::Nothing,
        |zones| {
            add_rows(zones, "left", 7, (0, 1));
            add_rows(zones, "right", 6, (14, 2));
            add_rows(zones, "small", 2, (11, 1));
        },
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    pharaohs,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Pyramids),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Pyramid,
        rules: RuleText {
            summary: "Three pyramids hold the whole deck.",
            layout: "All 52 cards lie open in three pyramids of seven, six and two rows.",
            stock: "All cards are dealt; there is no stock.",
            tip: "Take pairs from two different pyramids, so that none of them locks up.",
            objective: "Remove all 52 cards.",
            moves: &[
                "Remove two uncovered cards whose ranks add up to 13. Jack is 11 and Queen is 12.",
                "Remove an uncovered King by itself.",
                "Cards can be paired across the pyramids.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["three pyramids", "sum 13", "no stock"],
        navigation: Navigation::ExposedCards,
    },
);
