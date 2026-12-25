use super::sorting::SUITED_OR_EQUAL;
use super::table::{Table, ROWS};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("arachnida", "Arachnida", None);

pub fn arachnida() -> Arc<GameSpec> {
    Table {
        onto: Link {
            rank: RankStep::EqualOrDescending,
            ..Link::ANY
        },
        run: SUITED_OR_EQUAL,
        rows: Some(DealRowRule {
            require_no_empty: true,
            ..ROWS
        }),
        ..Table::spider(2, [vec![(6, 1); 4], vec![(5, 1); 6]].concat())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, arachnida, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Spider where cards of one rank can be stacked and moved together.",
        layout: "The first four columns hold six cards and the other six hold five. Only the last card of each is open. The other 50 cards are the stock.",
        moves: &[
            "Build the columns down whatever the suit, or with cards of the same rank. Cards move together if they go down in one suit or are all of the same rank.",
            "Any card or run can fill an empty column.",
            "A run from King to Ace in one suit goes to a foundation by itself.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Equal cards are a good place to park what is in the way. Take the stack apart again before the next row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "same suit or rank", "ten columns", "stock rows"],
    navigation: Navigation::Piles,
});
