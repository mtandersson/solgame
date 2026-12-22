use std::sync::Arc;

use super::builders::golf_profile;
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, Navigation, RuleText, Strip,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("golf-rush", "Golf Rush", None);
pub const GOLF_RUSH: &str = IDENTITY.key;

pub fn golf_rush() -> Arc<GameSpec> {
    golf_profile(IDENTITY, DealStep::OpenStaircase(ZoneRole::Tableau))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, golf_rush, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenWaste),
        activation: Activation::SelectThenPlace,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Clear an open staircase by following consecutive ranks in either direction.",
        layout: "Seven open columns grow from one card on the left to seven on the right. One card starts the target pile, and 23 remain in the stock.",
        stock: "Draw one to the target whenever you want. There is no second pass.",
        tip: "Look for a chain of neighbouring ranks before using up a stock card.",
        objective: "Clear the seven columns. Any stock cards left over do not count against a win.",
        moves: &[
            "Play one column's top card to the target if it is one rank higher or lower. Suits do not matter.",
            "Queen can follow King and King can follow Queen. Ace and King do not connect.",
            "No cards can be moved into a tableau column, even when it is empty.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["adjacent ranks", "open staircase", "no wrapping", "no redeal"],
    navigation: Navigation::Piles,
});
