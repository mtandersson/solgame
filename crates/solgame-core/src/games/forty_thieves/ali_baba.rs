use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ali-baba", "Ali Baba", None);

pub fn ali_baba() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            10,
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
    ali_baba,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "One deck, ten columns and a stock of only twelve cards.",
            layout: "Ten columns hold four open cards each. The other 12 cards are the stock.",
            stock:
                "Draw one card at a time to the waste and play its top card. There is no redeal.",
            tip: "Look for a column whose cards can all find a place, and clear that one first.",
            objective: "Build four suited foundations from Ace through King.",
            moves: &[
                "Build columns down one rank at a time in the same suit.",
                "Move an ordered run of one suit as one.",
                "An empty column takes any single card or movable run.",
                "Play top cards and the top of the waste to the foundations. Cards stay there.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["one deck", "suited runs", "single pass"],
        navigation: Navigation::Piles,
    },
);
