use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, homes_first, Feed, Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("octagon", "Octagon", None);

pub fn octagon() -> Arc<GameSpec> {
    Table {
        opening: homes_first(Rank::Ace, 2, equal(4, 5, 5)),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            4,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(3),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, octagon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Only four columns, but four passes through the stock.",
        layout: "The eight Aces start the foundations. Four columns hold five open cards each, and the other 76 cards are the stock.",
        tip: "Use the first pass to see the order of the cards, then plan the next one around the cards you still need.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "four columns", "aces dealt", "three redeals"],
    navigation: Navigation::Piles,
});
