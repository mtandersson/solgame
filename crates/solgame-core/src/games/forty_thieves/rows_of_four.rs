use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, waste_fills_gaps, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rows-of-four", "Rows of Four", None);

pub fn rows_of_four() -> Arc<GameSpec> {
    let table = Table {
        opening: equal(8, 4, 4),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(2),
            },
        )
    };
    waste_fills_gaps(table.spec(IDENTITY))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    rows_of_four,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Diplomat with two redeals, but gaps are filled only from the waste.",
            layout: "Eight columns hold four open cards each. The other 72 cards are the stock.",
            tip: "An empty column is no help for moving runs. Use it to dig through the waste.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "two redeals", "gaps from the waste"],
        navigation: Navigation::Piles,
    },
);
