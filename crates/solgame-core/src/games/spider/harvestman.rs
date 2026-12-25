use super::sorting::SUITED_OR_EQUAL;
use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("harvestman", "Harvestman", None);

pub fn harvestman() -> Arc<GameSpec> {
    Table {
        onto: SUITED_OR_EQUAL,
        run: SUITED_OR_EQUAL,
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(2, [vec![(6, 1); 4], vec![(5, 1); 6]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, harvestman, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Arachnida where you build down in suit only.",
        layout: "The first four columns hold six cards and the other six hold five. Only the last card of each is open. The other 50 cards are the stock.",
        tip: "A card fits on only a few others. Stack equal cards to get at the hidden ones.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "same suit or rank", "ten columns", "stock rows"],
    navigation: Navigation::Piles,
});
