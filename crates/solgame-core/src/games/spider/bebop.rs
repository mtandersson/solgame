use super::table::{Finish, Table, ANY_SUIT, ROWS};
use crate::games::klondike::table::allow_takeback;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bebop", "Bebop", None);

pub fn bebop() -> Arc<GameSpec> {
    let mut spec = Table {
        run: ANY_SUIT,
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(8, 1); 8])
    }
    .spec(IDENTITY);
    spec.deal_row = None;
    spec.flip_exposed = false;
    spec.course = Some(Course::Scatters);
    allow_takeback(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bebop, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Clear the open cards of a column, and its hidden cards rain down on the others.",
        layout: "Eight columns hold seven hidden cards and one open card each. The other 40 cards are the stock.",
        stock: "You never deal yourself. The stock deals a column again after its hidden cards have gone, five times in all.",
        moves: &[
            "Build the columns down whatever the suit. Open cards in sequence move together.",
            "The hidden cards of a column do not turn up one by one. Once its last open card has gone, the seven hidden cards are dealt open, one onto each other column. Then the stock deals the column again, seven hidden cards and an open one.",
            "When the stock is used up, such a column stays empty, and any card or run can fill it.",
            "The top card of a foundation can go back to a column where it fits.",
        ],
        tip: "Each cleared column puts one card on all the others. Arrange the open runs before you take the last one away.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "hidden cards"],
    navigation: Navigation::Piles,
});
