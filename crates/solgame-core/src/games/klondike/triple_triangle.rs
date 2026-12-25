use crate::games::klondike::table::{open_staircase, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-triangle", "Triple Triangle", None);

pub fn triple_triangle() -> Arc<GameSpec> {
    Table {
        opening: open_staircase(),
        takeback: true,
        ..Table::new(3, 13, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_triangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Eternal Triangle with three decks and thirteen columns.",
        layout: "Thirteen columns hold one to thirteen open cards. The other 65 cards are the stock.",
        tip: "Five more rows will cover the columns. Send the Aces and Twos home before each of them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "open tableau", "stock rows"],
    navigation: Navigation::Piles,
});
