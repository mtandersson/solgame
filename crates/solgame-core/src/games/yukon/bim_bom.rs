use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bim-bom", "Bim Bom", None);

pub fn bim_bom() -> Arc<GameSpec> {
    Table {
        onto: SAME_SUIT,
        run: Link::ANY,
        empty: EmptyAccepts::Any,
        opening: equal(8, 5, 5),
        takeback: true,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bim_bom, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Australian Patience with two decks, where any card fills a gap.",
        layout: "Eight columns hold five open cards each. The other 64 cards are the stock.",
        tip: "Each card has only two others that it can go to. Clear a column early, for there every card can start again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "Yukon", "build in suit", "one pass"],
    navigation: Navigation::Piles,
});
