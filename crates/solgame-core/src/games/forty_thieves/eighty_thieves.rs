use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eighty-thieves", "Eighty Thieves", None);

pub fn eighty_thieves() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 4, 10);
    spec.deal = vec![columns(vec![8; 10], 8), DealStep::REST];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eighty_thieves, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with four decks and columns twice as deep.",
        layout: "Ten columns of eight open cards. The other 128 cards form the stock.",
        tip: "Look for the column whose cards find new places soonest and work on that one alone.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
