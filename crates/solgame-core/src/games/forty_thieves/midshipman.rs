use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, OTHER_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("midshipman", "Midshipman", None);

pub fn midshipman() -> Arc<GameSpec> {
    Table {
        opening: equal(9, 4, 2),
        onto: OTHER_SUIT,
        run: OTHER_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, midshipman, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build on any suit but the card’s own.",
        layout: "Nine columns hold two hidden and two open cards each. The other 68 cards are the stock.",
        tip: "Most cards fit somewhere. Prefer the move that turns up a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "different suits", "single pass"],
    navigation: Navigation::Piles,
});
