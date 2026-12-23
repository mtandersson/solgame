use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::games::klondike::table::{equal, validated, Feed, Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("blockade", "Blockade", None);

pub fn blockade() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(12, 1, 1),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 12, Feed::Rows)
    }
    .spec(IDENTITY);
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    blockade,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Twelve columns in suit, covered row by row from the stock.",
            layout:
                "Twelve columns start with one open card each. The other 92 cards are the stock.",
            tip: "Every gap brings a new card, so play all you can before you deal the next row.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "same suit", "stock rows"],
        navigation: Navigation::Piles,
    },
);
