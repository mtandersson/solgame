use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-courtyard", "Big Courtyard", None);

pub fn big_courtyard() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 1, 1),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::Unlimited,
        empty: EmptyAccepts::Any,
        refill: true,
        ..Table::new(
            3,
            12,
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
    big_courtyard,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Courtyard with three decks, and whole runs in suit can move.",
            layout: "Twelve columns hold one open card each. The other 144 cards are the stock.",
            tip: "Every column you clear brings in a new card, so clear short columns first.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["three decks", "twelve columns", "automatic refill"],
        navigation: Navigation::Piles,
    },
);
