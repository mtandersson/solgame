use super::builders::{built_wastes, ONE_OF_EACH};
use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("granada", "Granada", None);

pub fn granada() -> Arc<GameSpec> {
    let shape = Shape::new(IDENTITY, 2);
    built_wastes(shape, ONE_OF_EACH, (8, 4), 4, EmptyAccepts::Any).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, granada, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Alhambra with four wastes to build on.",
        layout: "An Ace and a King of each suit start the foundations. Eight reserves hold four open cards each. The other 64 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Deal one card onto each of the four wastes. When the stock is empty, the wastes can be turned over together, twice in all.",
        moves: &[
            "The last card of each reserve can go to a foundation or to a waste. Nothing is put on the reserves.",
            "Build the wastes up or down in suit, one card at a time, with cards from the reserves and from each other. Ace and King are neighbours. An empty waste takes any card.",
        ],
        tip: "Bring the wastes in order before each deal. Four new cards cover them.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "both ways", "two redeals"],
    navigation: Navigation::Piles,
});
