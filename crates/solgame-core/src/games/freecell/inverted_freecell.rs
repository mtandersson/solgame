use std::sync::Arc;

use super::classic::freecell;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;
use crate::games::inverted::inverted;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("inverted-freecell", "Inverted FreeCell", None);

pub fn inverted_freecell() -> Arc<GameSpec> {
    let spec = inverted(freecell(), IDENTITY);
    spec.validate()
        .expect("built-in Inverted FreeCell rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, inverted_freecell, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::Cells), ..DesktopProfile::DEFAULT },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell turned around: foundations go down from the King, and columns go up.",
        layout: "Four columns receive seven cards and four receive six; every card is visible. Four reserve cells start empty.",
        tip: "Look for the Kings and Queens first. They are what the Aces and Twos are in FreeCell.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations down", "open information", "temporary cells"],
    navigation: Navigation::Piles,
});
