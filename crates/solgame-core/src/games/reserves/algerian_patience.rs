use super::builders::dealt_reserves;
use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("algerian-patience", "Algerian Patience", None);

pub fn algerian_patience() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    let down = row(4, (4., 0.));
    let down = shape.homes(Rank::King, RankStep::Descending, 13, down);
    shape.start_homes(&down, Rank::King);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(4, (0., 0.)));
    dealt_reserves(shape, 8, 6, RankStep::AdjacentWrap)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, algerian_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Carthage with columns that are built both ways.",
        layout: "A King of each suit starts a foundation. Eight columns start with one open card each, and six reserves hold six open cards each. The other 56 cards are the stock.",
        objective: "Build four foundations up in suit from Ace to King and four down in suit from King to Ace.",
        stock: "Deal two cards onto each reserve, four times. Then deal the last eight cards, one onto each column. There is no redeal.",
        moves: &[
            "Build the columns up or down in suit, one card at a time. Ace and King are neighbours. An empty column takes any card.",
            "The last card of each reserve can go to a column, a foundation or an empty reserve.",
            "An empty reserve holds any one card until the next deal.",
        ],
        tip: "Turn a run around by moving it card by card to another column.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "both ways", "no redeal"],
    navigation: Navigation::Piles,
});
