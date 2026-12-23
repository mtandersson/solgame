use std::sync::Arc;

use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::spider::SpiderProfile;
use crate::engine::{DealRowWidth, GameSpec};
use crate::games::large::{columns, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("spider-three-deck", "Spider Three Deck", None);

pub fn spider_three_deck() -> Arc<GameSpec> {
    let mut spec = enlarge(
        spider_with_profile(SpiderProfile::FourSuit),
        IDENTITY,
        3,
        12,
    );
    spec.deal = vec![columns([vec![5; 6], vec![4; 6]].concat(), 1), REST];
    if let Some(row) = &mut spec.deal_row {
        // 102 stock cards do not divide evenly over twelve columns.
        row.width = DealRowWidth::AllowFinalPartial;
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spider_three_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with three decks and twelve columns.",
        layout: "The first six columns hold five cards and the other six hold four, with only the last card of each open. The other 102 cards form the stock.",
        stock: "The stock deals one open card onto every column, once no column is empty. It deals eight full rows and a last one of six cards.",
        tip: "Build in suit whenever you can choose; mixed runs hold their cards in place.",
        objective: "Complete 12 runs from King down to Ace, each in a single suit.",
        moves: &[
            "Build columns downward regardless of suit.",
            "Move several cards together only when they form a run in one suit.",
            "Any card or run in suit can fill an empty column.",
            "A complete run from King to Ace goes home by itself.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "stock rows", "suited runs", "auto collection"],
    navigation: Navigation::Piles,
});
