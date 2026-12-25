use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("voracious", "Voracious", None);

pub fn voracious() -> Arc<GameSpec> {
    Table {
        opening: equal(12, 1, 1),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        refill: true,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, voracious, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Twelve columns in suit that swallow the top of the waste as soon as they are empty.",
        layout: "Twelve columns hold one open card each. The other 92 cards are the stock.",
        tip: "You choose when a column empties, so do it when the card you want is on the waste.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "twelve columns", "same suit", "one pass"],
    navigation: Navigation::Piles,
});
