use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::freecell::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("vineyard", "Vineyard", None);

pub fn vineyard() -> Arc<GameSpec> {
    Table::new(1, 10, 0).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    vineyard,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::BakersDozen,
        rules: RuleText {
            summary: "Ten open columns in alternating colours and no cells.",
            layout: "The first two columns hold six open cards each and the other eight hold five.",
            tip: "The first empty column decides the game. Pick a column that holds low cards.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["ten columns", "alternating colours", "open information"],
        navigation: Navigation::Piles,
    },
);
