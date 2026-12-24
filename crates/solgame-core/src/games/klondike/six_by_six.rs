use super::table::{equal, Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("six-by-six", "Six by Six", None);

pub fn six_by_six() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(6, 6, 6),
        onto: ANY_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(1, 6, Feed::Rows)
    }
    .spec(IDENTITY);
    if let Some(row) = &mut spec.deal_row {
        row.width = DealRowWidth::FirstOnly;
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    six_by_six,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "The stock falls on the first column, one card at a time.",
            layout: "Six columns of six open cards. The other 16 cards are the stock.",
            tip: "Keep the first column short. Whatever lies there is buried by the next card.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["any suit", "suited runs", "one pass"],
        navigation: Navigation::Piles,
    },
);
