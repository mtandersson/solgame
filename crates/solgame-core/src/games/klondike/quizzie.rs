use super::table::{open_staircase, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quizzie", "Quizzie", None);

pub fn quizzie() -> Arc<GameSpec> {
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
                redeals: Redeals::OneFewerEachPass,
            },
        )
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quizzie, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Inquisitor with fewer cards turned in each round.",
        layout: "Ten columns hold one to ten open cards. The other 49 cards are the stock.",
        tip: "Only two cards fit on each card. Keep an empty column for the cards that find no place.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "suited sequences", "fewer cards each round"],
});
