use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{DealStep, GameSpec, MaxRun, ZoneRole};
use crate::games::freecell::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("queen-victoria", "Queen Victoria", None);

pub fn queen_victoria() -> Arc<GameSpec> {
    use ZoneRole::{Reserve, Tableau};
    Table {
        reserves: 7,
        max_run: MaxRun::Unlimited,
        deal: vec![
            DealStep::OpenStaircase(Tableau),
            DealStep::OneEach {
                role: Reserve,
                face_up: true,
            },
        ],
        ..Table::new(1, 9, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, queen_victoria, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 300 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "King Albert where runs move as one.",
        layout: "Nine open columns hold one to nine cards. The other seven cards form the open reserve.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Clear the short columns first and move whole runs into them.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "Move an ordered run of alternating colours as one.",
            "An empty column takes any single card or run.",
            "Reserve cards go to a column or home. Nothing is placed in the reserve.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["open reserve", "alternating runs", "staircase"],
    navigation: Navigation::Piles,
});
