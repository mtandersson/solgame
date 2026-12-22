use std::sync::Arc;

use super::top_pairs::{top_pairs, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("doublets", "Doublets", None);
pub const DOUBLETS: &str = IDENTITY.key;

pub fn doublets() -> Arc<GameSpec> {
    top_pairs(IDENTITY, &[4; 12], 1, Supply::HiddenRefill)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, doublets, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::PairingColumns { columns: 12, refill: true }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear the table by removing equal ranks in pairs.",
        layout: "Twelve columns contain four cards each and only their tops are visible. Four cards start in a hidden refill pile.",
        stock: "Cards cannot be drawn or redealt by hand.",
        tip: "Pair cards to reveal the ranks buried deepest in the columns.",
        objective: "Remove all 52 cards in matching pairs.",
        moves: &[
            "Pair equal ranks at column ends. Removing a pair turns up the newly exposed cards. An emptied column takes one card from the hidden supply if any remain.",
            "Suits do not matter when two exposed ranks match.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal-rank pairs", "no manual draws"],
    navigation: Navigation::Piles,
});
