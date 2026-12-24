use super::builders::{add_cells, single_cards};
use crate::games::klondike::table::KINGS_ONLY;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("milligan-cell", "Milligan Cell", None);

pub fn milligan_cell() -> Arc<GameSpec> {
    let mut spec = single_cards(2, 8, KINGS_ONLY).spec(IDENTITY);
    add_cells(&mut spec, 4);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, milligan_cell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Miss Milligan with four free cells from the first card.",
        layout: "Eight columns start with one open card each, below four empty cells. The other 96 cards are the stock.",
        tip: "Cells are safe from the deals. Keep the low cards there that the next row would bury.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "free cells", "stock rows"],
    navigation: Navigation::Piles,
});
