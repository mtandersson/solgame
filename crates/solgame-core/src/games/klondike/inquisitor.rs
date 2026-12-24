use super::table::{open_staircase, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("inquisitor", "Inquisitor", None);
pub const INQUISITOR: &str = IDENTITY.key;

pub fn inquisitor() -> Arc<GameSpec> {
    Table {
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        opening: open_staircase(),
        takeback: true,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::Limited(2),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    inquisitor,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(10)),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Every card is in view, but only its own suit will do.",
            layout: "Ten columns hold one to ten open cards. The other 49 cards are the stock.",
            tip: "Gaps take any card. Use them to dig for the low cards you can see.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "suited sequences", "two redeals"],
        navigation: Navigation::Piles,
    },
);
