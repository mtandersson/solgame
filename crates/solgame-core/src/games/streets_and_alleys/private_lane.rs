use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::freecell::table::{Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("private-lane", "Private Lane", None);

pub fn private_lane() -> Arc<GameSpec> {
    Table {
        build: ANY_SUIT,
        ..Table::new(1, 8, 2)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, private_lane, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Beleaguered Castle with two cells.",
        layout: "The first four columns hold seven open cards each and the other four hold six. The two cells start empty.",
        tip: "Use the cells to reach the Aces, then empty them again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two cells", "eight columns", "open information"],
    navigation: Navigation::Piles,
});
