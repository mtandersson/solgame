use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-rail", "Triple Rail", None);

pub fn triple_rail() -> Arc<GameSpec> {
    Table {
        opening: equal(9, 1, 1),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::Any,
        ..Table::new(
            3,
            9,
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
    triple_rail,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Double Rail with three decks on nine columns.",
            layout: "Nine columns hold one open card each. The other 147 cards are the stock.",
            tip: "Runs of any suits move, so keep the long ones tidy and one column empty.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["three decks", "any suit", "runs move", "no redeal"],
        navigation: Navigation::Piles,
    },
);
