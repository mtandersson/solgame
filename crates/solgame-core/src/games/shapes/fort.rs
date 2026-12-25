use super::builders::{column, on_a_braid};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fort", "Fort", None);

pub fn fort() -> Arc<GameSpec> {
    let mut shape = on_a_braid(IDENTITY, 2, 21);
    let up = shape.homes(Rank::Ace, RankStep::Ascending, 13, column(4, (8., 0.)));
    let down = shape.homes(Rank::King, RankStep::Descending, 13, column(4, (9., 0.)));
    let cards = std::mem::take(&mut shape.0.deal);
    shape.start_homes(&up, Rank::Ace);
    shape.start_homes(&down, Rank::King);
    shape.0.deal.extend(cards);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fort, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Braid with four foundations going up and four going down.",
        layout: "An Ace and a King of each suit start the foundations. Twenty-one open cards lie in a braid. One card lies in each of the four fields at the corners and in each of the eight helpers beside it. The other 63 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "The end of the braid can go to a foundation. So can the cards in the fields and the helpers, and the top card of the waste.",
            "The four fields at the corners take the end of the braid as soon as they are empty.",
            "An empty helper takes the top card of the waste, and nothing else.",
        ],
        tip: "Every rank has two ways home. Use the one that keeps the braid moving.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "both ways", "two redeals"],
    navigation: Navigation::Piles,
});
