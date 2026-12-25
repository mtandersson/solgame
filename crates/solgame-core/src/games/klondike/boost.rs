use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("boost", "Boost", None);

pub fn boost() -> Arc<GameSpec> {
    Table {
        takeback: true,
        ..Table::new(
            1,
            4,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(2),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, boost, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Klondike on four columns, with most of the deck in the stock.",
        layout: "Four columns hold one to four cards, each with only its last card open. The other 42 cards are the stock.",
        tip: "There is room for only four Kings, so think about their colours before you put one down.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four columns", "draw one", "two redeals"],
});
