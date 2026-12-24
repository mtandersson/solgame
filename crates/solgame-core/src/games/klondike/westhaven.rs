use super::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("westhaven", "Westhaven", None);

pub fn westhaven() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 3, 1),
        empty: EmptyAccepts::Any,
        ..Table::new(1, 10, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, westhaven, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Westcliff dealt out in rows.",
        layout: "Ten columns of three cards, each with only its last card open. The other 22 cards are the stock.",
        tip: "Empty columns are easy to make here. Deal only when they no longer help.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["ten columns", "alternating colours", "stock rows"],
    navigation: Navigation::Piles,
});
