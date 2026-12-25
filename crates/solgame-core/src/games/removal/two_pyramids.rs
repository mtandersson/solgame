use super::builders::{add_rows, pairing, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("two-pyramids", "Two Pyramids", None);

pub fn two_pyramids() -> Arc<GameSpec> {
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
            add_rows(zones, "left", 7, (0, 1));
            add_rows(zones, "right", 7, (14, 1));
        },
    )
    .finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, two_pyramids, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Pyramids),
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pyramid with two decks and two pyramids side by side.",
        layout: "Two pyramids of seven rows hold 28 open cards each. The other 48 cards are the stock.",
        tip: "Keep the pyramids about equally high. Then their free cards match each other more often.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "sum 13", "two redeals"],
});
