use std::sync::Arc;

use super::table::{Table, Target};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eliminator", "Eliminator", None);

pub fn eliminator() -> Arc<GameSpec> {
    Table {
        decks: 1,
        columns: 4,
        height: 13,
        target: Target::Piles(6),
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eliminator, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Four long columns and six foundations to clear them on.",
        layout: "Four columns hold thirteen open cards each. The six foundations start empty.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Start a new foundation only when nothing fits on the others.",
        objective: "Play all 52 cards to the foundations.",
        moves: &[
            "Any top card can start a foundation.",
            "Play a column’s top card on the foundations if it is one rank higher or lower, whatever the suit.",
            "King and Ace are neighbours.",
            "Cards never move between columns, and empty columns stay empty.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["six foundations", "wrapping", "no stock"],
    navigation: Navigation::Piles,
});
