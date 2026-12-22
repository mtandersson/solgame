use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bakers", "Baker’s Game", None);
pub const BAKERS: &str = IDENTITY.key;

pub fn bakers() -> Arc<GameSpec> {
    build(Profile::Bakers, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::Cells), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build same-suit runs and use four cells to make room.",
        layout: "All cards are exposed across eight columns, with four empty reserve cells available at the start.",
        stock: "There is no stock or waste.",
        tip: "A spare cell is often more useful than one more card temporarily stored there.",
        objective: FOUNDATIONS,
        moves: &[
            "Build down in one suit; any rank can fill a vacancy.",
            "Each reserve cell holds a single card. Available cells and columns limit group moves.",
            "Once moved to a foundation, a card stays there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["free cells", "foundations", "same suit"],
    navigation: Navigation::Piles,
});
