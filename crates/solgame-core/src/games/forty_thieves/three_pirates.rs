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

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    three_pirates,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Forty Thieves with three waste piles.",
            layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
            tip: "Three wastes show three cards at once. Try to keep one of them short.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "three wastes", "single pass"],
        navigation: Navigation::Piles,
    },
);
