use std::sync::Arc;

use super::table::{Table, Target};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("ants", "Ants", None);

pub fn ants() -> Arc<GameSpec> {
    Table {
        decks: 1,
        columns: 4,
        height: 1,
        target: Target::Rows,
        wraps: true,
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, ants, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Four small games of Golf side by side.",
        layout: "Four cards start the foundations and four more start the columns. The other 44 cards are the stock.",
        stock: "Deal one open card onto each of the four columns, vacant ones too. There is no redeal.",
        tip: "A card you leave will be covered by the next deal. Play as many as you can first.",
        objective: "Play all 52 cards to the four foundations.",
        moves: &[
            "Play a column’s top card on any foundation if it is one rank higher or lower, whatever the suit.",
            "King and Ace are neighbours.",
            "Cards never move between columns.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["four foundations", "stock rows", "wrapping"],
    navigation: Navigation::Piles,
});
