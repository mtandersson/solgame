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
            tip: "A few empty columns decide the game. Hold on to them until you can join suits.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["open tableau", "thirteen columns", "no stock"],
        navigation: Navigation::Piles,
    },
);
