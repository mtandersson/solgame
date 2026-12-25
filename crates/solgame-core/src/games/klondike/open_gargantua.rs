use super::table::{open_staircase, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("open-gargantua", "Open Gargantua", None);

pub fn open_gargantua() -> Arc<GameSpec> {
    Table {
        opening: open_staircase(),
        takeback: true,
        ..Table::new(
            2,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    open_gargantua,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::Large),
        family: Family::Klondike,
        rules: RuleText {
            summary: "Double Klondike with all columns open.",
            layout: "Nine columns hold one to nine open cards. The other 59 cards are the stock.",
            tip: "Both cards of a kind may be in sight. Free the one that lies less deep.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["two decks", "open tableau", "draw one", "one redeal"],
    },
);
