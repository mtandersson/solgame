use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::DealRowRule;
use crate::engine::GameSpec;
use crate::games::spider::table::{Table, ROWS};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("spider-four-deck", "Spider Four Deck", None);

pub fn spider_four_deck() -> Arc<GameSpec> {
    Table {
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(4, vec![(6, 1); 13])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spider_four_deck, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider with four decks on thirteen columns.",
        layout: "Thirteen columns of six cards, only the last one open. The other 130 cards are the stock.",
        tip: "Ten rows are waiting. Finish a run or two between rows, or the columns grow too long to sort.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "thirteen columns", "stock rows"],
    navigation: Navigation::Piles,
});
