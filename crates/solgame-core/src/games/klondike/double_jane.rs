use crate::games::klondike::table::{open_staircase, Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-jane", "Double Jane", None);

pub fn double_jane() -> Arc<GameSpec> {
    Table {
        onto: ANY_SUIT,
        run: SAME_SUIT,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(
            4,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_jane, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Arabella with a fourth deck.",
        layout: "Thirteen columns hold one to thirteen open cards. The other 117 cards are the stock.",
        tip: "The stock is long and comes only once. Keep every rank open on some column so that the waste does not grow.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "suited runs", "open tableau", "one pass"],
    navigation: Navigation::Piles,
});
