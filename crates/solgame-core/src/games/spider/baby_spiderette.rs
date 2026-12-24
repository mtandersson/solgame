use super::table::{Table, ANY_SUIT, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("baby-spiderette", "Baby Spiderette", None);

pub fn baby_spiderette() -> Arc<GameSpec> {
    let columns = (1..=7).map(|height| (height, 1)).collect();
    Table {
        run: ANY_SUIT,
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(1, columns)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, baby_spiderette, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spiderette where runs of mixed suits move too.",
        layout: "Seven columns of one to seven cards, with only the top one open. The other 24 cards are the stock.",
        tip: "Turn up hidden cards with any run you can make, and sort the suits once a column is free.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["mixed runs", "stock rows"],
    navigation: Navigation::Piles,
});
