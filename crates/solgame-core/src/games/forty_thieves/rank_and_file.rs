use std::sync::Arc;

use super::builders::emperor_family;
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{GameSpec, MaxRun};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("rank-and-file", "Rank and File", None);
pub const RANK_AND_FILE: &str = IDENTITY.key;

pub fn rank_and_file() -> Arc<GameSpec> {
    emperor_family(IDENTITY, MaxRun::Unlimited)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, rank_and_file, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Move packed runs between ten columns while uncovering the hidden cards.",
        layout: "Each column holds three face-down cards under one face-up card. Two decks supply eight empty foundations and 64 cards in the stock.",
        tip: "A clear column can hold any properly ordered run, not just one starting with a King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colors", "group moves", "no redeal"],
    navigation: Navigation::Piles,
});
