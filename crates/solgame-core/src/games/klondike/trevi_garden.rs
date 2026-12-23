use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{DealStep, GameSpec, MaxRun, ZoneRole};
use crate::games::freecell::cell_builders::finish;
use crate::games::freecell::table::Table;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trevi-garden", "Trevi Garden", None);

pub fn trevi_garden() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Reserve, Tableau};
    let mut spec = Table {
        reserves: 14,
        max_run: MaxRun::Unlimited,
        deal: (0..6)
            .map(|row| DealStep::OneEach {
                role: Tableau,
                face_up: row % 2 == 1,
            })
            .chain([Cell, Reserve].map(|role| DealStep::OneEach {
                role,
                face_up: true,
            }))
            .collect(),
        ..Table::new(1, 6, 2)
    }
    .spec(IDENTITY);
    spec.flip_exposed = true;
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trevi_garden, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 240 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Stonewall with two cells.",
        layout: "Six columns hold six cards each, hidden and open in turn. Two cards fill the two cells and the other 14 form the open reserve.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Use reserve cards to turn up hidden ones. They are easier to spare than an empty column.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "Move an ordered run of alternating colours as one.",
            "An empty column takes any single card or run.",
            "Each cell holds one card of any kind.",
            "Reserve cards go to a cell, a column or home. Nothing is placed in the reserve.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two cells", "open reserve", "hidden cards"],
    navigation: Navigation::Piles,
});
