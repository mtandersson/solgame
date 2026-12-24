use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, MaxRun, RankStep, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ALTERNATING};

/// One rank up or down in the other colour.
const UP_OR_DOWN: Link = Link {
    rank: RankStep::Adjacent,
    ..ALTERNATING
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("foothold", "Foothold", None);

pub fn foothold() -> Arc<GameSpec> {
    Table {
        opening: equal(8, 5, 5),
        onto: UP_OR_DOWN,
        run: UP_OR_DOWN,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, foothold, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Columns build up or down in alternating colours.",
        layout: "Eight columns hold five open cards each. The other 64 cards are the stock.",
        tip: "Turning a run around frees cards: lay it over card by card onto a neighbour of its last card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "alternating colours"],
    navigation: Navigation::Piles,
});
