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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, brunswick, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Move exposed tails and add more cards a row at a time.",
        layout: "8 columns have one through 8 cards, with every card open. The stock has 68 cards.",
        stock: "Deal one open card to each column, even vacant ones. The final row deals 4 cards from the left. No redeal.",
        tip: "Use vacancies to uncover more cards before dealing another row.",
        objective: "Build eight suited foundations from Ace through King.",
        moves: &[
            "Move any exposed tail; its bottom card must fit on the next higher rank of the opposite colour.",
            "Any exposed tail can fill a vacancy, and newly exposed hidden cards turn up.",
            "Only a single top card goes home; foundation cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "Yukon", "stock rows"],
    navigation: Navigation::Piles,
});
