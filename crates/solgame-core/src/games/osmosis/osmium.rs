use super::table::{osmosis as table, Supply, BOARD};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("osmium", "Osmium", None);

pub fn osmium() -> Arc<GameSpec> {
    table(HomeOrder::AllAlike, 1, Supply::Waste(1)).build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, osmium, CatalogDetails {
    desktop: BOARD,
    family: Family::Calculation,
    rules: RuleText {
        summary: "Osmosis made heavier: all four suits must go home in exactly the same order of ranks.",
        layout: "One card starts the first foundation. Four columns hold four cards each, and only the top card is open. The rest make the stock.",
        tip: "Before you play a new rank to the fullest foundation, check that the other suits can follow with it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations in one order", "hidden cards", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
