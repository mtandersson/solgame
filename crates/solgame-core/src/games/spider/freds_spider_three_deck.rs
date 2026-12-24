use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::GameSpec;
use crate::games::spider::table::{Finish, Table, ROWS};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("freds-spider-three-deck", "Fred’s Spider Three Deck", None);

pub fn freds_spider_three_deck() -> Arc<GameSpec> {
    Table {
        finish: Finish::Singles,
        rows: Some(ROWS),
        ..Table::spider(3, vec![(5, 5); 13])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, freds_spider_three_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Fred’s Spider with three decks on thirteen columns.",
        layout: "Thirteen columns of five open cards. The other 91 cards are the stock.",
        tip: "Three of every card means three chances to start a foundation. Look for the Ace that lies highest.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open tableau", "three decks", "single cards home"],
    navigation: Navigation::Piles,
});
