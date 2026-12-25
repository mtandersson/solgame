use super::builders::{built_wastes, ONE_OF_EACH};
use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("reserves", "Reserves", None);

pub fn reserves() -> Arc<GameSpec> {
    let shape = Shape::new(IDENTITY, 2);
    let mut shape = built_wastes(shape, ONE_OF_EACH, (4, 12), 1, EmptyAccepts::None);
    for rule in &mut shape.0.rules {
        if rule.to == Waste {
            rule.onto.suit = SuitRule::Any;
        }
    }
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, reserves, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Four long reserves, and a waste that takes any suit.",
        layout: "An Ace and a King of each suit start the foundations. Four reserves hold twelve open cards each. The other 48 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice, with the cards that you have put on it.",
        moves: &[
            "The last card of each reserve can go to a foundation or to the waste. Nothing is put on the reserves.",
            "Build the waste up or down, whatever the suits, with cards from the reserves. Ace and King are neighbours. An empty waste takes a card only from the stock.",
        ],
        tip: "Each card of the stock can take several reserve cards with it. Follow such a chain to its end before you turn the next card.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "both ways", "two redeals"],
});
