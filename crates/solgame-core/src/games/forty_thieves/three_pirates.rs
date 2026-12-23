use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("three-pirates", "Three Pirates", None);

pub fn three_pirates() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 10, Feed::Wastes(3))
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, three_pirates, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with three waste piles.",
        layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
        stock: "Each deal puts one card on each of the three wastes. The last deal has only one card. There is no redeal.",
        tip: "Three wastes show three cards at once. Try to keep one of them short.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Cards move one at a time. A run moves in one step when empty columns could carry it card by card.",
            "An empty column takes any single card.",
            "Play top cards and the top card of each waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "three wastes", "single pass"],
    navigation: Navigation::Piles,
});
