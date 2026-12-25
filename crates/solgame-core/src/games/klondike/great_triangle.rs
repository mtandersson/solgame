use crate::games::klondike::table::{open_staircase, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("great-triangle", "Great Triangle", None);

pub fn great_triangle() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(
            3,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, great_triangle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Three decks in one large open triangle.",
        layout: "Thirteen columns hold one to thirteen open cards. The other 65 cards are the stock.",
        tip: "Any card can fill a gap. Empty the short columns first and use them to turn over the long ones.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "open tableau", "one pass"],
    navigation: Navigation::Piles,
});
