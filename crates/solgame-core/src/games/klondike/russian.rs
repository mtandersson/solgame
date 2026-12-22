use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{GameId, GameSpec, Redeals};
use crate::KlondikeLayout;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("russian", "Russian Solitaire", None);
pub const RUSSIAN: &str = IDENTITY.key;

/// Russian Solitaire shares the Yukon layout, with same-suit destinations.
pub fn russian() -> Arc<GameSpec> {
    build(
        GameId::new(IDENTITY.key),
        IDENTITY.title,
        1,
        Redeals::Limited(0),
        KlondikeLayout::Russian,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, russian, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Carry exposed groups together and build down within a suit.",
        layout: "The first column holds one open card. The other columns have one through six hidden cards plus five open cards apiece.",
        stock: "There is no stock or waste; every card is dealt at the start.",
        tip: "Look for the same-suit parent of an exposed group before freeing an empty column.",
        objective: FOUNDATIONS,
        moves: &[
            "Lift a face-up card with all cards above it, without reordering them.",
            "The leading card must fit one rank lower in the same suit.",
            "A King must lead a move into an empty column. Reveal any card you uncover.",
            "You may bring a foundation’s top card back down if it fits a column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "no stock"],
    navigation: Navigation::Piles,
});
