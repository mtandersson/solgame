use crate::games::klondike::table::{equal, homes_first, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("senate", "Senate", None);

pub fn senate() -> Arc<GameSpec> {
    Table {
        opening: homes_first(Rank::Ace, 2, equal(4, 1, 1)),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 4, Feed::Reserves { count: 8, cards: 1 })
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, senate, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Four columns and eight reserves that every deal covers again.",
        layout: "The eight Aces start the foundations. Four columns and eight reserves start with one open card each. The other 84 cards are the stock.",
        stock: "Deal one open card onto every reserve: ten full rows and a last row of four. No redeal.",
        tip: "With only four columns, an empty one is precious. Keep it for a card that frees more than one reserve.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "build in suit", "reserves", "stock rows"],
    navigation: Navigation::Piles,
});
