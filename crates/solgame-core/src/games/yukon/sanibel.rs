use crate::games::klondike::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sanibel", "Sanibel", None);

pub fn sanibel() -> Arc<GameSpec> {
    Table {
        run: Link::ANY,
        empty: EmptyAccepts::Any,
        opening: equal(10, 10, 7),
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sanibel, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Double Yukon with ten equal columns and four cards in the stock.",
        layout: "Ten columns hold three hidden cards and seven open ones. The other four cards are the stock.",
        tip: "Almost everything lies on the table. Dig for the thirty hidden cards, and save the stock for later.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "Yukon", "hidden cards", "one pass"],
    navigation: Navigation::Piles,
});
