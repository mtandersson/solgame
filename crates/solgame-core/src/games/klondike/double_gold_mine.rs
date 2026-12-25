use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("double-gold-mine", "Double Gold Mine", None);

pub fn double_gold_mine() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        opening: Vec::new(),
        takeback: true,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_gold_mine, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Gold Mine with two decks and nine columns.",
        layout: "Nine columns start empty. All 104 cards are in the stock.",
        tip: "The first few draws decide the game. Put high cards in the empty columns and keep one of them free for as long as you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "empty start", "draw three", "single pass"],
});
