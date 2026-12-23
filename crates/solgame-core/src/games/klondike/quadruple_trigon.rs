use std::sync::Arc;

use super::builders::allow_takeback;
use super::double_trigon::double_trigon;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("quadruple-trigon", "Quadruple Trigon", None);

pub fn quadruple_trigon() -> Arc<GameSpec> {
    let mut spec = enlarge(double_trigon(), IDENTITY, 4, 16);
    allow_takeback(&mut spec);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quadruple_trigon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build down in suit across sixteen columns dealt from four decks.",
        layout: "Sixteen columns hold one through sixteen cards with only the last one open. The other 72 cards form the stock.",
        tip: "Four copies of each card give you choices: extend the run that frees a hidden card, and do not hurry low cards home.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "same suit", "draw one", "unlimited redeals"],
    navigation: Navigation::Piles,
});
