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
        tip: "Look for a rank with all four cards near the ends of the columns, and start with that.",
        objective: "Build four suited foundations up from the rank of the first card you send home, with the Ace after the King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["chosen base", "four cells", "wrapping ranks"],
    navigation: Navigation::Piles,
});
