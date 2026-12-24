use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-limited", "Double Limited", None);

pub fn double_limited() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 4, 16);
    spec.deal = vec![columns(vec![3; 16], 3), DealStep::REST];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_limited, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Limited doubled to four decks and sixteen short columns.",
        layout: "Sixteen columns of three open cards. The other 160 cards form the stock.",
        tip: "Empty several of the short columns early, and avoid leaving low cards in the waste.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
})
.also_called(&["Carnation"]);
