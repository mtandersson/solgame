use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sevastopol", "Sevastopol", None);

pub fn sevastopol() -> Arc<GameSpec> {
    let columns = [3, 4, 3, 4, 3, 4, 3].map(|height| (height, 1)).into();
    Table {
        empty: EmptyAccepts::Any,
        rows: Some(ROWS),
        ..Table::scorpion(1, columns)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sevastopol, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Kiev with fewer hidden cards.",
        layout: "Seven columns with only the top card open: three cards in the first, third, fifth and seventh, four in the others. The other 27 cards are the stock.",
        tip: "Start with the short columns. Two hidden cards are soon turned up.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["unordered groups", "same suit", "stock rows"],
    navigation: Navigation::Piles,
});
