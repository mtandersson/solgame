use super::builders::{add_rows, pairing, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("anubis", "Anubis", None);

pub fn anubis() -> Arc<GameSpec> {
    pairing(
        IDENTITY,
        2,
        PairMatch::Sum(13),
        Supply::Wastes {
            count: 3,
            redeals: 2,
        },
        |zones| add_rows(zones, "pyramid", 9, (0, 1)),
    )
    .finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, anubis, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Pyramids),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Double Pyramid with three wastes.",
        layout: "Forty-five open cards form a pyramid of nine rows. The other 59 cards are the stock.",
        tip: "Pair wastes with each other when it uncovers a card you need, but keep partners for the lower rows of the pyramid.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "sum 13", "three wastes", "two redeals"],
    navigation: Navigation::ExposedCards,
});
