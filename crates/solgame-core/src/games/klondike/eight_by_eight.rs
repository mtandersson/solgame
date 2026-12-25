use crate::games::klondike::table::{Feed, Table, ANY_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("eight-by-eight", "Eight by Eight", None);

pub fn eight_by_eight() -> Arc<GameSpec> {
    Table {
        onto: ANY_SUIT,
        run: ANY_SUIT,
        max_run: MaxRun::OneToEmpty,
        empty: EmptyAccepts::Any,
        takeback: true,
        ..Table::new(
            2,
            8,
            Feed::Waste {
                draw: 3,
                redeals: Redeals::OneFewerEachPass,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, eight_by_eight, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build whatever the suit, and turn fewer cards in each round.",
        layout: "Eight columns hold one to eight cards, each with only its last card open. The other 68 cards are the stock.",
        tip: "Only one card at a time goes to an empty column, so keep the last cards of a run loose until you have a place for them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "any suit", "three passes"],
    navigation: Navigation::Piles,
});
