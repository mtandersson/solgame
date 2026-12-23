use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lucas-leaps", "Lucas Leaps", None);

pub fn lucas_leaps() -> Arc<GameSpec> {
    Table {
        opening: equal(13, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    lucas_leaps,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Thirteen columns, and runs in suit that move as one.",
            layout: "Thirteen columns hold four open cards each. The other 52 cards are the stock.",
            stock:
                "Draw one card at a time to the waste and play its top card. There is no redeal.",
            tip: "Empty two columns early, and the rest tends to follow.",
            objective: "Build eight suited foundations from Ace through King, two in each suit.",
            moves: &[
                "Build columns down one rank at a time in the same suit.",
                "Move an ordered run of one suit as one.",
                "An empty column takes any single card or movable run.",
                "Play top cards and the top of the waste to the foundations. Cards stay there.",
            ],
        },
        difficulty: Difficulty::Easy,
        tags: &["two decks", "thirteen columns", "suited runs"],
        navigation: Navigation::Piles,
    },
);
