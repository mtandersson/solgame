use std::sync::Arc;

use super::table::{equal, Feed, Table};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("irmgard", "Irmgard", None);
pub const IRMGARD: &str = IDENTITY.key;

pub fn irmgard() -> Arc<GameSpec> {
    Table {
        opening: equal(9, 3, 1),
        takeback: true,
        ..Table::new(2, 9, Feed::Rows)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, irmgard, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Nine short columns, stock rows, and gaps kept for Kings.",
        layout: "Nine columns hold three cards each, the last one open. The other 77 cards are the stock.",
        tip: "You may bring a card back from a foundation when a column needs it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "stock rows", "foundation takeback"],
    navigation: Navigation::Piles,
});
