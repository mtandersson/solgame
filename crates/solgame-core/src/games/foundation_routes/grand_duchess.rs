use super::rows::between_reserves;
use super::two_way::{up_and_down, Kind};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("grand-duchess", "Grand Duchess", None);

pub fn grand_duchess() -> Arc<GameSpec> {
    between_reserves(IDENTITY, up_and_down().map(Kind::empty))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grand_duchess, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Four open piles between two hidden reserves that open at the end of each round.",
        layout: "Four piles hold one open card each, and the reserves on both sides one hidden card each. The eight foundations start empty. The other 98 cards are the stock.",
        objective: "Bring all cards to the foundations: half of them up in suit from the Ace, the others down in suit from the King.",
        stock: "Press the stock to deal an open card to each pile and a hidden one to each reserve. When the stock is empty, all piles and reserves become the new stock without a shuffle. You can do that three times. In the last round the reserves get no cards.",
        moves: &[
            "The top card of each pile can go to a foundation.",
            "The reserves are turned up when the stock has run out. Then every card in them can be played, not only the last one.",
            "There is no other building.",
        ],
        tip: "Think of the redeal before you take a card from a reserve. The order of all other cards stays, so a gap brings new neighbours together.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "hidden reserves", "three redeals"],
    navigation: Navigation::Piles,
})
.also_called(&["Duchess de Luynes"]);
