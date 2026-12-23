use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, MaxRun, ZoneRole};
use crate::games::freecell::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("muse", "Muse", None);

pub fn muse() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Tableau};
    Table {
        max_run: MaxRun::Unlimited,
        deal: vec![
            DealStep::OpenStaircase(Tableau),
            DealStep::RoundRobin {
                role: Cell,
                face_up: true,
            },
        ],
        ..Table::new(1, 9, 7)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, muse, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "King Albert with seven cells instead of a reserve.",
        layout: "Nine open columns hold one to nine cards. The other seven cards fill the seven cells.",
        tip: "Each card that leaves a cell gives you a place to park another.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["seven cells", "alternating runs", "staircase"],
    navigation: Navigation::Piles,
});
