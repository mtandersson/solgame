use crate::games::klondike::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("phantom-blockade", "Phantom Blockade", None);

pub fn phantom_blockade() -> Arc<GameSpec> {
    Table {
        opening: equal(13, 3, 3),
        takeback: true,
        ..Table::new(2, 13, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, phantom_blockade, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Thirteen short open columns and five rows to come.",
        layout: "Thirteen columns hold three open cards each. The other 65 cards are the stock.",
        tip: "All cards on the table are in sight. Clear a column for a King before you deal the next row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "thirteen columns", "stock rows"],
    navigation: Navigation::Piles,
});
