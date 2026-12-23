use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals};
use crate::games::klondike::table::{equal, Feed, Table, ANY_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("little-forty", "Little Forty", None);

pub fn little_forty() -> Arc<GameSpec> {
    Table {
        opening: equal(10, 4, 4),
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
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
    little_forty,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(10)),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Any suit will do, with three walks through the stock.",
            layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
            tip: "Almost everything fits, so keep an eye on which low cards you bury.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "draw three", "two redeals"],
        navigation: Navigation::Piles,
    },
);
