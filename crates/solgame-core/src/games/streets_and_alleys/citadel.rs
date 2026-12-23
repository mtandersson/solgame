use std::sync::Arc;

use super::builders::{finish, suited_castle};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("citadel", "Citadel", None);
pub const CITADEL: &str = IDENTITY.key;

pub fn citadel() -> Arc<GameSpec> {
    let mut spec = suited_castle(IDENTITY);
    spec.deal[1] = DealStep::RoundRobinWithFoundationPromotions {
        role: ZoneRole::Tableau,
    };
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, citadel, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CastleHomes(8)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "The opening deal sends cards straight home whenever their suit is ready.",
        layout: "The four Aces begin in suited foundations. Deal the remaining cards in rows of eight; each next suited rank goes straight home instead of filling its column seat.",
        tip: "Check the foundations first: the opening can leave different ranks showing in each suit.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "single card"],
    navigation: Navigation::Piles,
});
