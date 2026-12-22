use std::sync::Arc;

use super::builders::{checked, renamed};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{ColourRule, GameSpec, Link, RankStep, SuitRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("moosehide", "Moosehide", None);
pub const MOOSEHIDE: &str = IDENTITY.key;

pub fn moosehide() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.onto = Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Different,
            };
        }
    }
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, moosehide, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Carry exposed tails as in Yukon, but build on a different suit.",
        layout: "Seven columns start with 1, 6, 7, 8, 9, 10 and 11 cards. The first is open; the other columns show five cards each.",
        stock: "The whole deck is on the table; there is no stock or redeal.",
        tip: "Same-colour cards of different suits can connect. Use that extra freedom to expose a hidden card.",
        objective: FOUNDATIONS,
        moves: &[
            "A face-up tail can travel intact even when its own cards are out of sequence.",
            "The first card in the tail must be one rank below the destination and of a different suit. Only a King can fill an empty column.",
            "Only a top card can go to a foundation. Cards sent there stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "different suits", "mixed tails"],
    navigation: Navigation::Piles,
});
