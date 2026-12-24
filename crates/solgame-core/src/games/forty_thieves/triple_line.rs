use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-line", "Triple Line", None);

pub fn triple_line() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 3, 3),
        onto: ALTERNATING,
        run: ALTERNATING,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::Any,
        refill: true,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_line, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Twelve columns that fill themselves, and runs that move.",
        layout: "Twelve columns hold three open cards each. The other 68 cards are the stock.",
        tip: "A gap fills from the waste at once. Empty a column when the card on the waste is one you want.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "automatic refill", "one redeal"],
    navigation: Navigation::Piles,
});
