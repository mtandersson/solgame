use std::sync::Arc;

use super::table::Table;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mrs-mop", "Mrs. Mop", None);

pub fn mrs_mop() -> Arc<GameSpec> {
    Table::spider(2, vec![(8, 8); 13]).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    mrs_mop,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Spider,
        rules: RuleText {
            summary: "Two decks, all open from the start, and nothing left to deal.",
            layout: "All 104 cards lie open in thirteen columns of eight.",
            stock: "All cards are dealt; there is no stock.",
            tip: "A few empty columns decide the game. Hold on to them until you can join suits.",
            objective: "Complete eight runs from King down to Ace, each in a single suit.",
            moves: &[
                "Place a card on any card one rank higher, whatever the suits.",
                "Move one card, or an open descending group of one suit.",
                "Any card or movable group may start an empty column.",
                "A full run from King to Ace in one suit goes home by itself.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["open tableau", "thirteen columns", "no stock"],
        navigation: Navigation::Piles,
    },
);
