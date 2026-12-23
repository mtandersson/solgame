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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rows_of_four, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Diplomat with two redeals, but gaps are filled only from the waste.",
        layout: "Eight columns hold four open cards each. The other 72 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. The waste can be turned over twice.",
        tip: "An empty column is no help for moving runs. Use it to dig through the waste.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move single cards only, never a run.",
            "Only the top of the waste fills an empty column, when you choose to place it.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "two redeals", "gaps from the waste"],
    navigation: Navigation::Piles,
});
