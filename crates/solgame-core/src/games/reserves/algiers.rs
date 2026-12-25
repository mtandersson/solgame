use super::builders::dealt_reserves;
use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("algiers", "Algiers", None);

pub fn algiers() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 3);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(12, (0., 0.)));
    dealt_reserves(shape, 12, 9, RankStep::Descending)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, algiers, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Carthage with three decks.",
        layout: "Twelve columns start with one open card each, and nine reserves hold six open cards each. The other 90 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Deal two cards onto each reserve. There is no redeal.",
        moves: &[
            "Build the columns down in suit, one card at a time. An empty column takes any card.",
            "The last card of each reserve can go to a column, a foundation or an empty reserve.",
            "An empty reserve holds any one card until the next deal.",
        ],
        tip: "With three copies of each card some can wait. Get the low ones out of the reserves first.",
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
