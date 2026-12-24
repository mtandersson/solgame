use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{
    equal, validated, with_cells, Feed, Table, ANY_SUIT, KINGS_ONLY,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("soother", "Soother", None);

pub fn soother() -> Arc<GameSpec> {
    let table = Table {
        opening: equal(9, 5, 5),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: KINGS_ONLY,
        ..Table::new(
            4,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    with_cells(&mut spec, 1, 8);
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, soother, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Four decks and one cell that holds a pile of eight cards.",
        layout: "Nine columns hold five open cards each, and the cell is empty. The other 163 cards are the stock.",
        tip: "The cell gives its cards back in reverse order. Put the card you need first in last.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "any suit", "one deep cell", "kings in gaps"],
    navigation: Navigation::Piles,
});
