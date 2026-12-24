use std::sync::Arc;

use super::table::{osmosis as table, Supply, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, HomeOrder};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("peek", "Peek", None);

pub fn peek() -> Arc<GameSpec> {
    table(HomeOrder::AsBefore, 4, Supply::Waste(3)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, peek, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Osmosis with every card in the columns open.",
        layout: "One card starts the first foundation. Four columns hold four open cards each. The rest make the stock.",
        tip: "You can see which ranks lie buried. Free the columns that hold what the first foundation lacks.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations in any order", "open columns", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
