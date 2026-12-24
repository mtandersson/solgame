use std::sync::Arc;

use super::table::{osmosis as table, Supply, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, HomeOrder};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("open-osmium", "Open Osmium", None);

pub fn open_osmium() -> Arc<GameSpec> {
    table(HomeOrder::AllAlike, 4, Supply::Open(35)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, open_osmium, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Osmium with the whole deck on the table, so the order can be planned from the start.",
        layout: "One card starts the first foundation. Four columns hold four open cards each. The other 35 cards lie open beside each other.",
        tip: "Write the order in your head from the covered cards: a rank can come up only when all four suits can reach it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations in one order", "open cards", "no stock"],
    navigation: Navigation::Piles,
});
