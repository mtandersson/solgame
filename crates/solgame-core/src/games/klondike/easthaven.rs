use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameId, GameSpec, Redeals};
use crate::KlondikeLayout;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("easthaven", "Easthaven", None);
pub const EASTHAVEN: &str = IDENTITY.key;

/// Easthaven (Kings only): no waste, one stock row per draw.
pub fn easthaven() -> Arc<GameSpec> {
    build(
        GameId::new(IDENTITY.key),
        IDENTITY.title,
        1,
        Redeals::Limited(0),
        KlondikeLayout::Easthaven,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, easthaven, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build alternating runs as the stock covers the board in rows.",
        layout: "Seven columns open with three cards each, the top one showing. The other 31 form the stock.",
        tip: "Move a useful exposed run before a stock row has a chance to cover it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "stock rows", "single pass"],
    navigation: Navigation::Piles,
});
