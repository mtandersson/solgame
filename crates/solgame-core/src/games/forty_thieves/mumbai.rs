use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, OTHER_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mumbai", "Mumbai", None);

pub fn mumbai() -> Arc<GameSpec> {
    Table {
        opening: equal(13, 3, 2),
        onto: OTHER_SUIT,
        run: OTHER_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            3,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, mumbai, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Indian with three decks on thirteen columns.",
        layout: "Thirteen columns hold three cards each, and the first card of each is face down. The other 117 cards are the stock.",
        tip: "A card fits on any suit but its own. Use that to turn up the thirteen hidden cards early.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "thirteen columns", "other suits"],
    navigation: Navigation::Piles,
});
