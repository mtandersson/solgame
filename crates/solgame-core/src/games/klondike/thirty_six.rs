use super::table::{equal, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("thirty-six", "Thirty-Six", None);

pub fn thirty_six() -> Arc<GameSpec> {
    Table {
        opening: equal(6, 6, 6),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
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
    thirty_six,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Six by six open cards that build in any suit.",
            layout: "Six columns of six open cards. The other 16 cards are the stock.",
            tip: "Since suits do not matter, order the columns by rank and empty one early.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["any suit", "open cards", "one pass"],
        navigation: Navigation::Piles,
    },
);
