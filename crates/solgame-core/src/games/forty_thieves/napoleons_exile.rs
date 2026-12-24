use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("napoleons-exile", "Napoleon's Exile", None);

pub fn napoleons_exile() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::OneWithEmptyBuffers,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, napoleons_exile, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves where suits do not matter in the columns.",
        layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
        tip: "Nearly everything fits somewhere. Watch out for low cards that end up buried in the wrong order.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "single cards", "no redeal"],
    navigation: Navigation::Piles,
});
