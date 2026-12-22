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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, griffon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Move exposed tails and add more cards a row at a time.",
        layout: "7 columns have one through 7 cards, with every card open. The stock has 76 cards.",
        stock: "Deal one open card to each column, even vacant ones. The final row deals 6 cards from the left. No redeal.",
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
