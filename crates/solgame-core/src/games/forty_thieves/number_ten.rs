use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("number-ten", "Number Ten", None);

pub fn number_ten() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 2),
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, number_ten, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Half the table is hidden, but runs of alternating colours move together.",
        layout: "Ten columns hold two hidden and two open cards each. The other 64 cards are the stock.",
        tip: "Turn up the hidden cards before you go deep into the stock.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colours", "single pass"],
    navigation: Navigation::Piles,
});
