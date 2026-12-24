use super::table::{columns_then_cells, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("flipper", "Flipper", None);

pub fn flipper() -> Arc<GameSpec> {
    let mut spec = Table {
        max_run: MaxRun::Unlimited,
        deal: columns_then_cells(vec![8, 7, 7, 8, 7, 7, 8]),
        ..Table::new(1, 7, 7)
    }
    .spec(IDENTITY);
    spec.flip_exposed = true;
    let cells = spec.zones_of(ZoneRole::Cell);
    for (column, cell) in spec.zones_of(ZoneRole::Tableau).into_iter().zip(cells) {
        spec.zones[column.index()].blocked_by = vec![cell];
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, flipper, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Seven cells, each of which locks the column below it while it is in use.",
        layout: "All 52 cards lie open in seven columns: eight cards in the first, fourth and seventh, seven in the others. Each column has a cell above it, and the cells start empty.",
        moves: &[
            "Build the columns down in alternating colours. Any run of cards in this order moves together.",
            "Any card or run can fill an empty column.",
            "Each cell holds one card of any kind. While a cell holds a card, the last card of the column below it is turned down: no card can leave that column or go on it.",
            "Build the foundations up in suit from Ace to King.",
        ],
        tip: "Put a card in the cell above a column that you do not need for a while.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["locked columns", "free runs", "seven cells"],
    navigation: Navigation::Piles,
});
