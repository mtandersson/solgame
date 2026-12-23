use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-napoleon", "Little Napoleon", None);

pub fn little_napoleon() -> Arc<GameSpec> {
    Table {
        opening: equal(8, 4, 1),
        onto: ANY_SUIT,
        run: SAME_SUIT,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, little_napoleon, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build on any suit, but only one suit moves together.",
        layout: "Eight columns hold four cards each, with only the last one open. The other 72 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "Mixed runs are quick to make and slow to undo. Match suits where you can.",
        objective: "Build eight suited foundations from Ace through King, two in each suit.",
        moves: &[
            "Build columns down one rank at a time, whatever the suits.",
            "Move an ordered run of one suit as one.",
            "An empty column takes any single card or movable run.",
            "Turn up any hidden card you uncover.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "suited runs", "single pass"],
    navigation: Navigation::Piles,
});
