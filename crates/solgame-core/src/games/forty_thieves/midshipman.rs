use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, OTHER_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("midshipman", "Midshipman", None);

pub fn midshipman() -> Arc<GameSpec> {
    Table {
        opening: equal(9, 4, 2),
        onto: OTHER_SUIT,
        run: OTHER_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, midshipman, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build on any suit but the card’s own.",
        layout: "Nine columns hold two hidden and two open cards each. The other 68 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Most cards fit somewhere. Prefer the move that turns up a hidden card.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build down one rank at a time on a card of another suit.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "An empty column takes any single card.",
            "Turn up any hidden card you uncover.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "different suits", "single pass"],
    navigation: Navigation::Piles,
});
