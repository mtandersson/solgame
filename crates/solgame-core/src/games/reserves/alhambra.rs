use super::builders::{built_wastes, ONE_OF_EACH};
use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("alhambra", "Alhambra", None);

pub fn alhambra() -> Arc<GameSpec> {
    let shape = Shape::new(IDENTITY, 2);
    built_wastes(shape, ONE_OF_EACH, (8, 4), 1, EmptyAccepts::Any).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, alhambra, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Dig out the reserves by building on the waste.",
        layout: "An Ace and a King of each suit start the foundations. Eight reserves hold four open cards each. The other 64 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice, with the cards that you have put on it.",
        moves: &[
            "The last card of each reserve can go to a foundation or to the waste. Nothing is put on the reserves.",
            "Build the waste up or down in suit with cards from the reserves. Ace and King are neighbours. An empty waste takes any card.",
        ],
        tip: "A card on the waste comes back in the next round. Put it there while that is still to come.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "both ways", "two redeals"],
    navigation: Navigation::Piles,
});
