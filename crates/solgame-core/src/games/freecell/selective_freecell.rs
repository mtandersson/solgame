use std::sync::Arc;

use super::table::{Table, ALTERNATING, UP_SUITED_WRAP};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, RankStep};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("selective-freecell", "Selective FreeCell", None);
pub const SELECTIVE_FREECELL: &str = IDENTITY.key;

pub fn selective_freecell() -> Arc<GameSpec> {
    Table {
        build: Link {
            rank: RankStep::DescendingWrap,
            ..ALTERNATING
        },
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::SharedFoundationBase,
        ..Table::new(1, 8, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, selective_freecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell where your first card home decides where all homes start.",
        layout: "All 52 cards lie open in eight columns: seven cards in the first four, six in the others. The four cells and four homes start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Look for a rank with all four cards near the ends of the columns, and start with that.",
        objective: "Build four suited foundations up from the rank you chose, going from King to Ace, until each holds 13 cards.",
        moves: &[
            "Build columns down in alternating colours. A King may lie on an Ace.",
            "An empty column takes any card. Runs move in one step when the empty cells and columns could carry them card by card.",
            "Each cell holds one card of any kind.",
            "Send any card home first. The other homes then start with the same rank, and an Ace follows a King.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["chosen base", "four cells", "wrapping ranks"],
    navigation: Navigation::Piles,
});
