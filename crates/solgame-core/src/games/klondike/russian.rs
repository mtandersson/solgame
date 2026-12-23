use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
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
    family: Family::Yukon,
    rules: RuleText {
        summary: "Carry exposed groups together and build down within a suit.",
        layout: "The first column holds one open card. The other columns have one through six hidden cards plus five open cards apiece.",
        tip: "Look for the same-suit parent of an exposed group before freeing an empty column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "no stock"],
    navigation: Navigation::Piles,
});
