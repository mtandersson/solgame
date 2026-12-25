use super::builders::{built_wastes, ONE_OF_EACH};
use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;
use ZoneRole::{Reserve, Stock};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("grants-reinforcement", "Grant's Reinforcement", None);

pub fn grants_reinforcement() -> Arc<GameSpec> {
    let shape = Shape::new(IDENTITY, 2);
    let mut shape = built_wastes(shape, ONE_OF_EACH, (4, 12), 1, EmptyAccepts::None);
    shape.0.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Reserve,
        fallback: None,
    });
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grants_reinforcement, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Alhambra with four long reserves that get reinforcements from the stock.",
        layout: "An Ace and a King of each suit start the foundations. Four reserves hold twelve open cards each. The other 48 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice, with the cards that you have put on it.",
        moves: &[
            "The last card of each reserve can go to a foundation or to the waste. Nothing is put on the reserves.",
            "Build the waste up or down in suit with cards from the reserves. Ace and King are neighbours. An empty waste takes a card only from the stock.",
            "An empty reserve takes the next card of the stock at once.",
        ],
        tip: "Work on one reserve at a time. Once it is empty, the stock gives you a second card to play all the time.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "both ways", "two redeals"],
    navigation: Navigation::Piles,
});
