use super::builders::dealt_reserves;
use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "algerian-patience-three-decks",
    "Algerian Patience (Three Decks)",
    None,
);

pub fn algerian_patience_three_decks() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 3);
    let up = row(12, (0., 0.));
    let up = shape.homes(Rank::Ace, RankStep::Ascending, 13, up);
    shape.start_homes(&up, Rank::Ace);
    dealt_reserves(shape, 8, 8, RankStep::AdjacentWrap)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, algerian_patience_three_decks, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Algerian Patience with three decks, and all Aces at home.",
        layout: "The twelve Aces start the foundations. Eight columns start with one open card each, and eight reserves hold six open cards each. The other 88 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Deal two cards onto each reserve, five times. Then deal the last eight cards, one onto each column. There is no redeal.",
        moves: &[
            "Build the columns up or down in suit, one card at a time. Ace and King are neighbours. An empty column takes any card.",
            "The last card of each reserve can go to a column, a foundation or an empty reserve.",
            "An empty reserve holds any one card until the next deal.",
        ],
        tip: "Eight columns have to do for twelve suits. Join runs of the same suit when you can.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "both ways", "no redeal"],
    navigation: Navigation::Piles,
});
