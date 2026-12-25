use super::builders::rising;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("churchill", "Churchill", None);

pub fn churchill() -> Arc<GameSpec> {
    rising(IDENTITY, 6)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, churchill, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "A reserve that only leaves for the foundations, and rows that spare the runs from a King.",
        layout: "Ten columns hold one, two, three, four, five, five, four, three, two and one cards. Only the last card of each is open. Six open cards are the reserve, and the other 68 are the stock.",
        stock: "Deal one open card onto each column, empty ones too. A column that ends in a run in alternating colours from a King down gets no card. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Only a King, or a run headed by a King, can fill an empty column.",
            "The last card of the reserve can only go to a foundation.",
            "No card comes back from the foundations.",
            "A hidden card turns up as soon as nothing lies on it.",
        ],
        tip: "The reserve must go home card by card. See which cards it needs first and dig for them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "stock rows"],
    navigation: Navigation::Piles,
})
.also_called(&["Prime Minister"]);
