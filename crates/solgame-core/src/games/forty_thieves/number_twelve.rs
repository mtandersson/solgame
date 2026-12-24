use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("number-twelve", "Number Twelve", None);

pub fn number_twelve() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 4, 2),
        onto: ALTERNATING,
        run: ALTERNATING,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::Any,
        ..Table::new(
            3,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, number_twelve, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Number Ten with three decks and twelve columns.",
        layout: "Twelve columns hold four cards each, and the first two of each are face down. The other 108 cards are the stock.",
        tip: "Whole runs move, so join them early and turn up the hidden cards underneath.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "alternating colours", "hidden cards", "runs move"],
    navigation: Navigation::Piles,
});
