use super::builders::by_suit;
use crate::games::klondike::table::{Feed, Table, ANY_SUIT, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lady-cadogan", "Lady Cadogan", None);

pub fn lady_cadogan() -> Arc<GameSpec> {
    let table = Table {
        onto: ANY_SUIT,
        run: SAME_SUIT,
        ..Table::new(
            2,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    };
    by_suit(table, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lady_cadogan, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Rouge et Noir by suit, with an easy way of building.",
        layout: "Ten columns hold one to ten cards, each with only its last card open. The other 49 cards are the stock.",
        objective: "One foundation of each suit is built up from Ace to King. The other four take a whole run from King to Ace, one of each suit.",
        moves: &[
            "Build the columns down whatever the suit. Only cards in sequence in one suit move together.",
            "Only a King, or a run headed by a King, can fill an empty column.",
            "A full run from King to Ace in one suit goes to its foundation by itself. Single cards never go there, and no card comes back from the foundations.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "The stock can be turned over as often as you like, so wait for the card of the right suit when you build a run.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "suited runs", "unlimited redeals", "runs home"],
    navigation: Navigation::Piles,
});
