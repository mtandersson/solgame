use crate::games::klondike::table::{open_staircase, Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("arabella", "Arabella", None);

pub fn arabella() -> Arc<GameSpec> {
    Table {
        onto: ANY_SUIT,
        run: SAME_SUIT,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(
            3,
            13,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, arabella, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Lady Jane with three decks, where only Kings fill the gaps.",
        layout: "Thirteen columns hold one to thirteen open cards. The other 65 cards are the stock.",
        tip: "Any suit fits, but only cards of one suit move on together. Build in suit where you can.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "suited runs", "open tableau", "one pass"],
    navigation: Navigation::Piles,
});
