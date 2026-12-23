use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::freecell::cell_builders::finish;
use crate::games::freecell::table::Table;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stewart", "Stewart", None);

pub fn stewart() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = Table {
        deal: std::iter::once(DealStep::RankToSuitPiles {
            role: Foundation,
            rank: Rank::Ace,
        })
        .chain((0..4).map(|row| DealStep::OneEach {
            role: Tableau,
            face_up: row % 2 == 1,
        }))
        .collect(),
        ..Table::new(1, 12, 0)
    }
    .spec(IDENTITY);
    spec.flip_exposed = true;
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stewart, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Twelve short columns where every other card is hidden.",
        layout: "Four Aces start the foundations. Twelve columns hold four cards each. The first and third are hidden, the second and last are open.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Three moves clear most columns down to one card. Plan them as a set.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty columns could carry them card by card.",
            "Turn up any hidden card you uncover.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["aces dealt", "hidden cards", "twelve columns"],
    navigation: Navigation::Piles,
});
