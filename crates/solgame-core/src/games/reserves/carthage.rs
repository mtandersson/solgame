use super::builders::dealt_reserves;
use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("carthage", "Carthage", None);

pub fn carthage() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (0., 0.)));
    dealt_reserves(shape, 8, 6, RankStep::Descending)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, carthage, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "The stock deals to the reserves, and you build in suit on the columns.",
        layout: "Eight columns start with one open card each, and six reserves hold six open cards each. The other 60 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Deal two cards onto each reserve. There is no redeal.",
        moves: &[
            "Build the columns down in suit, one card at a time. An empty column takes any card.",
            "The last card of each reserve can go to a column, a foundation or an empty reserve.",
            "An empty reserve holds any one card until the next deal.",
        ],
        tip: "Empty a reserve before you deal, and take what it hides to the columns.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
