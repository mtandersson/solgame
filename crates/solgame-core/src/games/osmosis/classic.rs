use std::sync::Arc;

use super::table::{osmosis as table, Supply, BOARD};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, Difficulty, Family, Navigation, RuleText,
};
use crate::engine::{GameSpec, HomeOrder};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("osmosis", "Osmosis", None);

pub fn osmosis() -> Arc<GameSpec> {
    table(HomeOrder::AsBefore, 1, Supply::Waste(3)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, osmosis, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Ranks seep from one foundation to the next: each suit may only use ranks that the suit before it already has.",
        layout: "One card starts the first foundation. Four columns hold four cards each, and only the top card is open. The rest make the stock.",
        tip: "Fill the first foundation whenever you can. Every rank it lacks holds up the three others.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations in any order", "hidden cards", "draw three", "unlimited redeals"],
    navigation: Navigation::Piles,
}).also_called(&["Treasure Trove"]);
