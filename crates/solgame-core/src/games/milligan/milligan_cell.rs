use std::sync::Arc;

use super::builders::{add_cells, single_cards};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::klondike::table::{validated, KINGS_ONLY};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("milligan-cell", "Milligan Cell", None);

pub fn milligan_cell() -> Arc<GameSpec> {
    let mut spec = single_cards(2, 8, KINGS_ONLY).spec(IDENTITY);
    add_cells(&mut spec, 4);
    validated(spec)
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
