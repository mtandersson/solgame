use std::sync::Arc;

use super::builders::{finish, suited_castle};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("beleaguered-castle", "Beleaguered Castle", None);
pub const BELEAGUERED_CASTLE: &str = IDENTITY.key;

pub fn beleaguered_castle() -> Arc<GameSpec> {
    finish(suited_castle(IDENTITY))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, beleaguered_castle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CastleHomes(8)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "The four Aces start at home, leaving a fully open board.",
        layout: "Four suited foundations start with their Aces. The other 48 cards form eight columns of six, all face up.",
        tip: "An empty column gives you room to set aside a card that blocks a useful sequence.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "single card"],
    navigation: Navigation::Piles,
}).also_called(&["Laying Siege", "Sham Battle"]);
