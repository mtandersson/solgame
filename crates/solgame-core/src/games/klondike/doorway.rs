use super::table::{equal, with_cells, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("doorway", "Doorway", None);

pub fn doorway() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(5, 1, 1),
        onto: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            5,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    with_cells(&mut spec, 2, 1);
    let cells = spec.zones.iter_mut();
    let cells = cells.filter(|zone| zone.role == ZoneRole::Cell);
    for (cell, rank) in cells.zip([Rank::King, Rank::Queen]) {
        cell.empty_override = Some(EmptyAccepts::Rank(rank));
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, doorway, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Five columns, with a door for one King and one for a Queen.",
        layout: "Five columns start with one open card each. Beside them stand two empty cells. The other 47 cards are the stock.",
        tip: "Four Kings and four Queens block the columns. Let the doors take the ones that come first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["single cards", "any suit", "one pass"],
    navigation: Navigation::Piles,
});
