use std::sync::Arc;

use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{DealStep, GameSpec};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-spider", "Big Spider", None);

pub fn big_spider() -> Arc<GameSpec> {
    let mut spec = enlarge(
        spider_with_profile(SpiderProfile::FourSuit),
        IDENTITY,
        3,
        13,
    );
    spec.deal = vec![columns(vec![6; 13], 1), DealStep::REST];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_spider, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "A harder three-deck Spider with deeper columns.",
        layout: "Thirteen columns hold six cards each, with only the last card of each open. The other 78 cards form the stock.",
        tip: "Build in suit whenever you can choose; mixed runs hold their cards in place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "stock rows", "suited runs", "auto collection"],
    navigation: Navigation::Piles,
});
