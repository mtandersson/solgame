use std::sync::Arc;

use super::table::{Table, ALL_TO_COLUMNS, UP_SUITED_WRAP};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-freecell", "Double FreeCell", None);
pub const DOUBLE_FREECELL: &str = IDENTITY.key;

pub fn double_freecell() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    Table {
        homes: 4,
        deal: vec![
            DealStep::RankToSuitPiles {
                role: Foundation,
                rank: Rank::Ace,
            },
            ALL_TO_COLUMNS,
        ],
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::None,
        ..Table::new(2, 10, 6)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_freecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Two decks on four homes that each go round twice.",
        layout: "One Ace of each suit starts a home. The other 100 cards lie open in ten columns of ten, and the six cells start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "The second Ace of a suit has to wait for the first King. Do not let it block a column.",
        objective: "Build each of the four homes in suit from Ace to King, and then from Ace to King once more.",
        moves: &[
            ALTERNATE,
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "A home goes on from King to the second Ace of its suit.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "six cells", "four homes"],
    navigation: Navigation::Piles,
});
