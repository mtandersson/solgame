use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dimes", "Dimes", None);

pub fn dimes() -> Arc<GameSpec> {
    Table {
        opening: equal(8, 1, 1),
        base: Rank::Ten,
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dimes, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "The foundations begin with Tens and end with Nines.",
        layout: "Eight columns hold one open card each. The other 96 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Nines go home last. Leave them where they are not in the way.",
        objective: "Build eight suited foundations up from Ten to Nine, two in each suit. The Ace follows the King.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "An empty column takes any single card.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "tens first", "single pass"],
    navigation: Navigation::Piles,
});
