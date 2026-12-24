use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kiev", "Kiev", None);

pub fn kiev() -> Arc<GameSpec> {
    Table {
        empty: EmptyAccepts::Any,
        rows: Some(ROWS),
        ..Table::scorpion(1, vec![(4, 1); 7])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kiev, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Ukrainian Solitaire with a stock that is dealt in rows.",
        layout: "Seven columns of four cards, with only the top one open. The other 24 cards are the stock.",
        tip: "A row lands on finished work too. Now and then it pays to deal before you have made every move.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "stock rows"],
    navigation: Navigation::Piles,
});
