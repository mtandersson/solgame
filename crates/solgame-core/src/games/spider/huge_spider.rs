use std::sync::Arc;

use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::GameSpec;
use crate::games::large::{columns, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("huge-spider", "Huge Spider", None);

pub fn huge_spider() -> Arc<GameSpec> {
    let mut spec = enlarge(
        spider_with_profile(SpiderProfile::FourSuit),
        IDENTITY,
        4,
        20,
    );
    spec.deal = vec![columns([vec![6; 8], vec![5; 12]].concat(), 1), REST];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, huge_spider, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with four decks spread over twenty columns.",
        layout: "The first eight columns hold six cards and the other twelve hold five, with only the last card of each open. The other 100 cards form the stock.",
        stock: "The stock deals one open card onto every column, once no column is empty. There are five rows.",
        tip: "Build in suit whenever you can choose; mixed runs hold their cards in place.",
        objective: "Complete 16 runs from King down to Ace, each in a single suit.",
        moves: &[
            "Build columns downward regardless of suit.",
            "Move several cards together only when they form a run in one suit.",
            "Any card or run in suit can fill an empty column.",
            "A complete run from King to Ace goes home by itself.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "stock rows", "suited runs", "auto collection"],
    navigation: Navigation::Piles,
});
