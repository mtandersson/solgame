use std::sync::Arc;

use super::table::{osmosis as table, Supply, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, HomeOrder};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("open-peek", "Open Peek", None);

pub fn open_peek() -> Arc<GameSpec> {
    table(HomeOrder::AsBefore, 4, Supply::Open(35)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, open_peek, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Osmosis with the whole deck on the table, so you see at once how it goes.",
        layout: "One card starts the first foundation. Four columns hold four open cards each. The other 35 cards lie open beside each other.",
        tip: "Only the twelve covered cards can stop you. Free them first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["foundations in any order", "open cards", "no stock"],
    navigation: Navigation::Piles,
});
