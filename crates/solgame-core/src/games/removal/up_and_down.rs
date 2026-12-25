use super::builders::{add_rows, add_triangle, pairing, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("up-and-down", "Up and Down", None);

pub fn up_and_down() -> Arc<GameSpec> {
    pairing(
        IDENTITY,
        2,
        PairMatch::Sum(13),
        Supply::Waste {
            draw: 1,
            redeals: Redeals::Limited(2),
            open: true,
        },
        |zones| {
            add_rows(zones, "pyramid", 7, (0, 1));
            add_triangle(zones, 7, (13, 1));
        },
    )
    .finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, up_and_down, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Pyramids),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "One pyramid stands on its base and another on its tip.",
        layout: "A pyramid and an upside-down pyramid hold 28 open cards each. The other 48 cards are the stock.",
        tip: "The pyramid on its tip starts with a single free card. Give it every match you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "sum 13", "upside down", "two redeals"],
});
