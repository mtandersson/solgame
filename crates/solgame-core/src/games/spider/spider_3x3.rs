use crate::games::prelude::*;
use crate::games::spider::table::{Table, ROWS};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spider-3x3", "Spider 3x3", None);

pub fn spider_3x3() -> Arc<GameSpec> {
    Table {
        run_suits: Some([Suit::Spades, Suit::Hearts, Suit::Diamonds].repeat(3)),
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(3, vec![(5, 1); 13])
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, spider_3x3, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Three decks, three suits.",
        layout: "The spades, hearts and diamonds of three decks. Thirteen columns get five cards each, only the last one open. The other 52 cards are the stock.",
        tip: "Every card has three copies. If one is buried, look for another before you dig.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three suits", "three decks", "thirteen columns", "stock rows"],
    navigation: Navigation::Piles,
});
