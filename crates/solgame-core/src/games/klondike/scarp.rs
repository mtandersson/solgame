use crate::games::klondike::table::{open_staircase, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("scarp", "Scarp", None);

pub fn scarp() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(3, 13, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, scarp, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Triple Triangle where any card can fill a gap.",
        layout: "Thirteen columns hold one to thirteen open cards. The other 65 cards are the stock.",
        tip: "An empty column is worth more than a tidy run. Use it before the next row fills it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "open tableau", "stock rows"],
    navigation: Navigation::Piles,
});
