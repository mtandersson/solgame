use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("thirty-nine-steps", "Thirty Nine Steps", None);

pub fn thirty_nine_steps() -> Arc<GameSpec> {
    Table {
        opening: equal(13, 3, 3),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thirty_nine_steps, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Thirteen short columns make for an open game.",
        layout: "Thirteen columns hold three open cards each. The other 65 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Short columns empty quickly. Use the gaps to keep the waste low.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "An empty column takes any single card.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "thirteen columns", "single cards"],
    navigation: Navigation::Piles,
});
