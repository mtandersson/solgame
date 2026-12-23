use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("waxing-moon", "Waxing Moon", None);

pub fn waxing_moon() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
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
    waxing_moon,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Single cards only, and gaps for Kings alone.",
            layout: "Twelve columns hold four open cards each. The other 56 cards are the stock.",
            stock:
                "Draw one card at a time to the waste and play its top card. There is no redeal.",
            tip: "A long run can only be taken apart card by card. Build it where it can stay.",
            objective: "Build eight suited foundations from Ace through King, two in each suit.",
            moves: &[
                "Build columns down one rank at a time in the same suit.",
                "Move single cards only, never a run.",
                "Only a King starts an empty column.",
                "Play top cards and the top of the waste to the foundations. Cards stay there.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "kings only", "single cards"],
        navigation: Navigation::Piles,
    },
);
