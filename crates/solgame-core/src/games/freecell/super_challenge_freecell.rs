use std::sync::Arc;

use super::table::{Table, ALL_TO_COLUMNS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("super-challenge-freecell", "Super Challenge FreeCell", None);
pub const SUPER_CHALLENGE_FREECELL: &str = IDENTITY.key;

pub fn super_challenge_freecell() -> Arc<GameSpec> {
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
    .kings_only()
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, super_challenge_freecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Aces and Twos at the bottom, and only Kings may fill a gap.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. An Ace lies at the bottom of each of the first four and a Two at the bottom of each of the others.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Before you clear a column, see which King can take it over.",
        objective: "Build four suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "Only a King, or a run it leads, starts an empty column. A run may hold one card more than there are empty cells.",
            "Each cell holds one card of any kind.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["buried aces", "kings only", "four cells"],
    navigation: Navigation::Piles,
});
