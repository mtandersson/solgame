use std::sync::Arc;

use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{DealRowWidth, DealStep, GameSpec};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("spider-three-deck", "Spider Three Deck", None);

pub fn spider_three_deck() -> Arc<GameSpec> {
    let mut spec = enlarge(
        spider_with_profile(SpiderProfile::FourSuit),
        IDENTITY,
        3,
        12,
    );
    spec.deal = vec![
        columns([vec![5; 6], vec![4; 6]].concat(), 1),
        DealStep::REST,
    ];
    if let Some(row) = &mut spec.deal_row {
        // 102 stock cards do not divide evenly over twelve columns.
        row.width = DealRowWidth::AllowFinalPartial;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spider_three_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with three decks and twelve columns.",
        layout: "The first six columns hold five cards and the other six hold four, with only the last card of each open. The other 102 cards form the stock.",
        tip: "Build in suit whenever you can choose; mixed runs hold their cards in place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "stock rows", "suited runs", "auto collection"],
    navigation: Navigation::Piles,
});
