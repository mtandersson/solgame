use crate::games::klondike::table::{Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dieppe", "Dieppe", None);

pub fn dieppe() -> Arc<GameSpec> {
    Table {
        opening: vec![DealStep::RowsSendingHome {
            role: ZoneRole::Tableau,
            rows: 3,
            sent: SentHome::AfterRowRefilled,
        }],
        onto: ANY_SUIT,
        run: ANY_SUIT,
        empty: EmptyAccepts::Any,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dieppe, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Congress with three rows, where runs move and any card fills a gap.",
        layout: "Eight open columns have three cards each. After every row of the deal, cards that fit go to the foundations and the next cards take their places.",
        tip: "A gap takes a whole run, so use it to free the low cards behind a King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "runs", "one pass"],
    navigation: Navigation::Piles,
});
