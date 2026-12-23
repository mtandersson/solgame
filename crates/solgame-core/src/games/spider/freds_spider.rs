use std::sync::Arc;

use super::table::{Finish, Table, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("freds-spider", "Fred’s Spider", None);

pub fn freds_spider() -> Arc<GameSpec> {
    Table {
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(2, vec![(5, 5); 10])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    freds_spider,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Spider,
        rules: RuleText {
            summary: "An open Spider where cards go home one by one.",
            layout: "Ten columns of five open cards. The other 54 cards are the stock.",
            tip: "Bring the Aces and Twos home early, and the columns shorten by themselves.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["open tableau", "two decks", "single cards home"],
        navigation: Navigation::Piles,
    },
);
