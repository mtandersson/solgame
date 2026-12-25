use super::table::{equal, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("taking-silk", "Taking Silk", None);

pub fn taking_silk() -> Arc<GameSpec> {
    Table {
        opening: equal(6, 4, 4),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    taking_silk,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::Large),
        family: Family::Klondike,
        rules: RuleText {
            summary: "Thirty-Six with two decks and still only six columns.",
            layout: "Six open columns of four cards. The other 80 cards are the stock.",
            tip:
                "Eight Kings share six columns. Empty a column late, when the high cards have come.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "any suit", "six columns", "no redeal"],
    },
);
