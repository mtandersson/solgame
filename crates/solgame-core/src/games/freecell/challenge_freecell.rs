use std::sync::Arc;

use super::table::{Table, ALL_TO_COLUMNS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("challenge-freecell", "Challenge FreeCell", None);
pub const CHALLENGE_FREECELL: &str = IDENTITY.key;

pub fn challenge_freecell() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    Table {
        deal: vec![
            DealStep::RanksToPiles {
                role: Tableau,
                ranks: [[Rank::Ace; 4], [Rank::Two; 4]].concat(),
            },
            ALL_TO_COLUMNS,
        ],
        ..Table::new(1, 8, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, challenge_freecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with every Ace and Two at the bottom of a column.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. An Ace lies at the bottom of each of the first four and a Two at the bottom of each of the others.",
        stock: "All cards are dealt; there is no stock.",
        tip: "No card goes home before a column is cleared. Pick the first column by what lies on its Ace.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["buried aces", "four cells", "open information"],
    navigation: Navigation::Piles,
});
