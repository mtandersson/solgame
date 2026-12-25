use super::builders::built_wastes;
use crate::games::prelude::*;
use crate::games::shapes::builders::Shape;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-alhambra", "Big Alhambra", None);

pub fn big_alhambra() -> Arc<GameSpec> {
    use Suit::{Clubs, Diamonds, Hearts, Spades};
    let up = [Clubs, Diamonds, Hearts, Spades, Clubs, Spades];
    let down = [Diamonds, Hearts, Clubs, Diamonds, Hearts, Spades];
    let shape = Shape::new(IDENTITY, 3);
    built_wastes(shape, (&up, &down), (10, 4), 1, EmptyAccepts::Any).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_alhambra, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Alhambra with three decks.",
        layout: "Six Aces and six Kings start the foundations. Ten reserves hold four open cards each. The other 104 cards are the stock.",
        objective: "Build six foundations up in suit from Ace to King, two of them in clubs and two in spades. Build the other six down in suit from King to Ace, two of them in diamonds and two in hearts.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice, with the cards that you have put on it.",
        moves: &[
            "The last card of each reserve can go to a foundation or to the waste. Nothing is put on the reserves.",
            "Build the waste up or down in suit with cards from the reserves. Ace and King are neighbours. An empty waste takes any card.",
        ],
        tip: "Black cards go home faster from below and red cards from above. Keep that in mind when you build on the waste.",
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "reserve", "both ways", "two redeals"],
    navigation: Navigation::Piles,
});
