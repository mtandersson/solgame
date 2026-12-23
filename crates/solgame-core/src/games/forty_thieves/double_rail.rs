use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-rail", "Double Rail", None);

pub fn double_rail() -> Arc<GameSpec> {
    Table {
        opening: equal(5, 1, 1),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            5,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    double_rail,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Two decks run through five columns.",
            layout: "Five columns hold one open card each. The other 99 cards are the stock.",
            stock:
                "Draw one card at a time to the waste and play its top card. There is no redeal.",
            tip: "Runs of any suit move as one. Shift them about to let low cards out.",
            objective: "Build eight suited foundations from Ace through King, two in each suit.",
            moves: &[
                "Build columns down one rank at a time, whatever the suits.",
                "Move an ordered run as one, whatever its suits.",
                "An empty column takes any single card or movable run.",
                "Play top cards and the top of the waste to the foundations. Cards stay there.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "five columns", "single pass"],
        navigation: Navigation::Piles,
    },
);
