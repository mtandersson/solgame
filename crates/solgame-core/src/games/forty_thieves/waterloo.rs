use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("waterloo", "Waterloo", None);

pub fn waterloo() -> Arc<GameSpec> {
    Table {
        opening: equal(6, 1, 1),
        onto: ANY_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, waterloo, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Six single cards against a stock of 98.",
        layout: "Six columns hold one open card each. The other 98 cards are the stock.",
        tip: "Start long columns with high cards. A low card at the bottom blocks its column at once.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "six columns", "suited runs"],
    navigation: Navigation::Piles,
});
