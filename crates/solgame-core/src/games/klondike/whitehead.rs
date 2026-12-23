use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameId, GameSpec, Redeals};
use crate::KlondikeLayout;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("whitehead", "Whitehead", None);
pub const WHITEHEAD: &str = IDENTITY.key;

pub fn whitehead() -> Arc<GameSpec> {
    build(
        GameId::new(IDENTITY.key),
        IDENTITY.title,
        1,
        Redeals::Limited(0),
        KlondikeLayout::Whitehead,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, whitehead, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build with matching colours and make the most of one stock pass.",
        layout: "Seven columns of one through seven cards start fully exposed. The remaining 24 cards are in the stock.",
        tip: "Put same-suit cards together when you can, so a packed group remains movable.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "same colour", "single pass"],
    navigation: Navigation::Piles,
});
