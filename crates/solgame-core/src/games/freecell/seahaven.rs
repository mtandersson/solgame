use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("seahaven-towers", "Seahaven Towers", None);
pub const SEAHAVEN: &str = IDENTITY.key;

pub fn seahaven() -> Arc<GameSpec> {
    build(Profile::Seahaven, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, seahaven, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::TenCells), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build within each suit across ten columns, with four reserve cells.",
        layout: "Ten columns each receive five exposed cards. The first two of four reserve cells hold the remaining cards.",
        stock: "There is no stock or waste.",
        tip: "Free an occupied cell early if you can; a King is the only way to reuse an empty column.",
        objective: FOUNDATIONS,
        moves: &[
            "Play one card at a time and build down within a suit.",
            "Any card may occupy a free cell, but only a King may fill an empty column.",
            "Cards cannot come back from foundations.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["free cells", "foundations", "same suit", "single card"],
    navigation: Navigation::Piles,
});
