use std::sync::Arc;

use super::table::{osmosis as table, Supply, Table, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, HomeOrder};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bridesmaids", "Bridesmaids", None);

pub fn bridesmaids() -> Arc<GameSpec> {
    (Table {
        columns: 0,
        cards: (0, 0),
        ..table(HomeOrder::AsBefore, 0, Supply::Waste(3))
    })
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bridesmaids, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Osmosis without columns: everything comes from the stock, three cards at a time.",
        layout: "One card starts the first foundation. The other 51 cards make the stock.",
        tip: "Taking one card changes which cards come up next time round, so a card you leave now may help you later.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations in any order", "no columns", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
});
