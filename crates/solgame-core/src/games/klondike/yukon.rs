use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{GameId, GameSpec, Redeals};
use crate::KlondikeLayout;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yukon", "Yukon", None);
pub const YUKON: &str = IDENTITY.key;

/// Yukon has neither a stock nor a waste; any fully exposed suffix can travel.
pub fn yukon() -> Arc<GameSpec> {
    build(
        GameId::new(IDENTITY.key),
        IDENTITY.title,
        1,
        Redeals::Limited(0),
        KlondikeLayout::Yukon,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yukon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Move whole groups of exposed cards without putting them in order first.",
        layout: "The first column starts with one open card. The remaining six have one through six hidden cards and five open cards each.",
        stock: "There is no stock or waste; all cards start in the columns.",
        tip: "Use the loose group rule to reach buried cards, even when the moved cards are not in sequence.",
        objective: FOUNDATIONS,
        moves: &[
            "Lift any face-up card with every card covering it, even if they are unordered.",
            "Only the leading card has to fit: one rank lower and the opposite colour.",
            "A King must lead a move into an empty column. Reveal any card you uncover.",
            "You may bring a foundation’s top card back down if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "unordered groups", "no stock"],
    navigation: Navigation::Piles,
});
