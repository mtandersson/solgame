use super::builders::by_suit;
use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("forty-devils", "Forty Devils", None);

pub fn forty_devils() -> Arc<GameSpec> {
    let table = Table {
        opening: equal(10, 4, 4),
        onto: SAME_SUIT,
        run: SAME_SUIT,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    by_suit(table, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, forty_devils, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Forty Thieves where half of the cards go home in whole runs.",
        layout: "Ten columns hold four open cards each. The other 64 cards are the stock.",
        objective: "One foundation of each suit is built up from Ace to King. The other four take a whole run from King to Ace, one of each suit.",
        moves: &[
            "Build the columns down in suit. Cards in sequence move together.",
            "Any card or run can fill an empty column.",
            "A full run from King to Ace in one suit goes to its foundation by itself. Single cards never go there, and no card comes back from the foundations.",
        ],
        tip: "A run on its way to the foundations needs a King. Give the first empty column to one.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "suited runs", "open", "one pass", "runs home"],
    navigation: Navigation::Piles,
});
