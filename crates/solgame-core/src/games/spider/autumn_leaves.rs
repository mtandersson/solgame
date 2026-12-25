use super::table::{Finish, Table, ROWS, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("autumn-leaves", "Autumn Leaves", None);

pub fn autumn_leaves() -> Arc<GameSpec> {
    let columns = [4, 4, 3, 3, 4, 4].map(|height| (height, 1)).into();
    Table {
        onto: SAME_SUIT.step(RankStep::Lower),
        rows: Some(ROWS),
        finish: Finish::Columns(SAME_SUIT),
        ..Table::spider(1, columns)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, autumn_leaves, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Spider,
    rules: RuleText {
        summary: "A card may lie on any higher card of its suit.",
        layout: "Six columns have four, four, three, three, four and four cards, with only the last one open. The other 30 cards are the stock.",
        objective: "Bring each suit into one column, in order from King down to Ace.",
        stock: "Deal one open card onto each column, empty ones too. There are five rows, and no redeal.",
        moves: &[
            "Put a card on any higher card of the same suit. The ranks do not have to follow each other.",
            "Cards of one suit move together only if their ranks follow each other. Any card or run can fill an empty column.",
            "A hidden card is turned up when it comes to the end of its column.",
        ],
        tip: "A gap in a sequence is easy to make and hard to mend. Leave room for the cards that are missing.",
    },
    difficulty: Difficulty::Hard,
    tags: &["spider", "same suit", "gaps in sequence"],
});
