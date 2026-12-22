use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("freecell", "FreeCell", None);
pub const FREECELL: &str = IDENTITY.key;

pub fn freecell() -> Arc<GameSpec> {
    build(Profile::Classic, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freecell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::Cells), safe_home: true, staged_runs: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "All cards are visible. Use four temporary cells to open up moves.",
        layout: "Four columns receive seven cards and four receive six; every card is visible. Four reserve cells start empty.",
        stock: "There is no stock or waste; all 52 cards are in the opening deal.",
        tip: "Keep a cell or a column vacant rather than filling it just because you can.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            "Each free cell holds one card, and an empty column accepts any rank.",
            "Available cells and empty columns determine how many cards can move together.",
            "Once moved to a foundation, a card stays there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open information", "temporary cells"],
    navigation: Navigation::Piles,
});
