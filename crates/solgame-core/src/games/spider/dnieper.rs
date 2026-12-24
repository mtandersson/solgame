use super::table::{Table, ROUND_IN_SUIT, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dnieper", "Dnieper", None);

pub fn dnieper() -> Arc<GameSpec> {
    Table {
        onto: ROUND_IN_SUIT,
        empty: EmptyAccepts::Any,
        rows: Some(ROWS),
        ..Table::scorpion(1, vec![(4, 1); 7])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dnieper, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Kiev where a King can lie on the Ace of its suit.",
        layout: "Seven columns of four cards, with only the top one open. The other 24 cards are the stock.",
        tip: "A King on an Ace is out of the way for a while, but a run from King to Ace still has to be made in one piece.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["unordered groups", "same suit", "king on ace", "stock rows"],
    navigation: Navigation::Piles,
});
