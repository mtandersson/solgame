use std::sync::Arc;

use super::builders::row_stock_yukon;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brunswick", "Brunswick", None);
pub const BRUNSWICK: &str = IDENTITY.key;

pub fn brunswick() -> Arc<GameSpec> {
    row_stock_yukon(IDENTITY, 8, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    brunswick,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Yukon,
        rules: RuleText {
            summary: "Move exposed tails and add more cards a row at a time.",
            layout:
                "8 columns have one through 8 cards, with every card open. The stock has 68 cards.",
            tip: "Use vacancies to uncover more cards before dealing another row.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "Yukon", "stock rows"],
        navigation: Navigation::Piles,
    },
);
