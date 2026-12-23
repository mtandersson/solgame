use std::sync::Arc;

use super::builders::row_stock_yukon;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("griffon", "Griffon", None);
pub const GRIFFON: &str = IDENTITY.key;

pub fn griffon() -> Arc<GameSpec> {
    row_stock_yukon(IDENTITY, 7, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    griffon,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Yukon,
        rules: RuleText {
            summary: "Move exposed tails and add more cards a row at a time.",
            layout:
                "7 columns have one through 7 cards, with every card open. The stock has 76 cards.",
            tip: "Use vacancies to uncover more cards before dealing another row.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "Yukon", "stock rows"],
        navigation: Navigation::Piles,
    },
);
