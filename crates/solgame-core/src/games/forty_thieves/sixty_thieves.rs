use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sixty-thieves", "Sixty Thieves", None);

pub fn sixty_thieves() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 3, 12);
    spec.deal = vec![columns(vec![5; 12], 5), DealStep::REST];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sixty_thieves, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Forty Thieves with a third deck and two more columns.",
        layout: "Twelve columns of five open cards. The other 96 cards form the stock.",
        tip: "An empty column is worth more than a tidy one. Clear one before the waste grows deep.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
