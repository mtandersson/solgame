use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rueil", "Rueil", None);

pub fn rueil() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 5, 5),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::Any,
        ..Table::new(
            3,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    rueil,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Marie Rose with a second pass through the stock.",
            layout: "Twelve columns hold five open cards each. The other 96 cards are the stock.",
            tip: "Save an empty column for the second pass, when you know which cards are coming.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["three decks", "same suit", "runs move", "one redeal"],
        navigation: Navigation::Piles,
    },
);
