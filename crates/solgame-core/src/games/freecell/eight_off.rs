use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-off", "Eight Off", None);
pub const EIGHT_OFF: &str = IDENTITY.key;

pub fn eight_off() -> Arc<GameSpec> {
    build(Profile::EightOff, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_off, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCells), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Use eight cells and play one card at a time.",
        layout: "Each of eight columns begins with six open cards. Four of eight reserve cells are already filled.",
        stock: "There is no stock or waste.",
        tip: "Keep some cells free and leave an empty column available when you need to move a King.",
        objective: FOUNDATIONS,
        moves: &[
            "Move one card at a time; build down in the same suit.",
            "Only a King may fill a vacant column; each reserve cell can hold one card.",
            "Cards cannot come back from foundations.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["free cells", "foundations", "same suit", "single card"],
    navigation: Navigation::Piles,
});
