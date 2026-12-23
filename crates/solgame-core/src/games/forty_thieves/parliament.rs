use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, Redeals};
use crate::games::klondike::table::{equal, homes_first, waste_fills_gaps, Feed, Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("parliament", "Parliament", None);

pub fn parliament() -> Arc<GameSpec> {
    let table = Table {
        opening: homes_first(Rank::Ace, 2, equal(8, 1, 1)),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    waste_fills_gaps(table.spec(IDENTITY))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, parliament, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Congress with all eight Aces home from the start.",
        layout: "The eight Aces start the foundations. Eight columns hold one open card each, and the other 88 cards are the stock.",
        tip: "Wait for a high card on the waste before you fill an empty column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "aces dealt", "gaps from the waste"],
    navigation: Navigation::Piles,
});
