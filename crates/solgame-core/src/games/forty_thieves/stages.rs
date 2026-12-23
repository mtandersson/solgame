use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stages", "Stages", None);

pub fn stages() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 1, 1),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            12,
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
    stages,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Busy Aces where a run in suit moves as one.",
            layout: "Twelve columns hold one open card each. The other 92 cards are the stock.",
            stock:
                "Draw one card at a time to the waste and play its top card. There is no redeal.",
            tip: "Join short runs to free columns, and keep one free for the waste.",
            objective: "Build eight suited foundations from Ace through King, two in each suit.",
            moves: &[
                "Build columns down one rank at a time in the same suit.",
                "Move an ordered run of one suit as one.",
                "An empty column takes any single card or movable run.",
                "Play top cards and the top of the waste to the foundations. Cards stay there.",
            ],
        },
        difficulty: Difficulty::Easy,
        tags: &["two decks", "twelve columns", "suited runs"],
        navigation: Navigation::Piles,
    },
);
