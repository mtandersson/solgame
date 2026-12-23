use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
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
        stock: "All cards are dealt; there is no stock.",
        tip: "Each card that leaves a cell gives you a place to park another.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "Move an ordered run of alternating colours as one.",
            "An empty column takes any single card or run.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["seven cells", "alternating runs", "staircase"],
    navigation: Navigation::Piles,
});
