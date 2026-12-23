use std::sync::Arc;

use super::builders::{single_pass, tableau_rules, validated};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thumb-and-pouch", "Thumb and Pouch", None);
pub const THUMB_AND_POUCH: &str = IDENTITY.key;

pub fn thumb_and_pouch() -> Arc<GameSpec> {
    let mut spec = single_pass(IDENTITY.key, IDENTITY.title);
    for rule in tableau_rules(&mut spec) {
        rule.run.colour = ColourRule::Any;
        rule.run.suit = SuitRule::Different;
        rule.onto = rule.run;
        rule.empty = EmptyAccepts::Any;
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, thumb_and_pouch, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build descending runs across different suits, even when their colours match.",
        layout: "Seven columns start with one through seven cards, only the uppermost card showing. The other 24 are in the stock.",
        tip: "A gap makes room for a useful sequence even when you have no King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "different suits", "single pass"],
    navigation: Navigation::Piles,
});
