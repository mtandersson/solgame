use super::builders::rising;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("pitt-the-younger", "Pitt the Younger", None);

pub fn pitt_the_younger() -> Arc<GameSpec> {
    rising(IDENTITY, 11)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pitt_the_younger, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Churchill with a reserve of eleven cards.",
        layout: "Ten columns hold one, two, three, four, five, five, four, three, two and one cards. Only the last card of each is open. Eleven open cards are the reserve, and the other 63 are the stock.",
        stock: "Deal one open card onto each column, empty ones too. A column that ends in a run in alternating colours from a King down gets no card. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Only a King, or a run headed by a King, can fill an empty column.",
            "The last card of the reserve can only go to a foundation.",
            "No card comes back from the foundations.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "Eleven cards wait in line. A low card near the bottom of the reserve holds back its whole suit, so keep the other copy within reach.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "stock rows"],
    navigation: Navigation::Piles,
});
