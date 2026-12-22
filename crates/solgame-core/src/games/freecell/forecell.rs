use std::sync::Arc;

use super::builders::build;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;
use crate::freecell::Profile;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("forecell", "ForeCell", None);
pub const FORECELL: &str = IDENTITY.key;

pub fn forecell() -> Arc<GameSpec> {
    build(Profile::Classic, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, forecell, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::Cells),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build four foundations with all four holding cells occupied at the start.",
        layout: "Eight columns hold six open cards each, and every cell starts with one card.",
        stock: "The entire deck starts face up on the board, with no stock or redeal.",
        tip: "Free a cell early to make moving ordered runs possible.",
        objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
        moves: &[
            "Build columns downward by one rank, alternating red and black.",
            "Only a King or a legal King-led run can fill an empty column.",
            "An ordered run may contain one more card than the number of empty cells. Empty columns never increase that limit.",
            "Cells hold one card at a time, and foundations take single cards in suit.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["filled cells", "king vacancies", "alternating colors", "no stock"],
    navigation: Navigation::Piles,
});
