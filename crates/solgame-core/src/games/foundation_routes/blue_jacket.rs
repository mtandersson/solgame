use super::gallery::reel;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("blue-jacket", "Blue Jacket", None);

pub fn blue_jacket() -> Arc<GameSpec> {
    reel(IDENTITY, 2, true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, blue_jacket, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Gallery),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Virginia Reel where an empty reserve takes any card.",
        layout: "A Two, a Three and a Four start the three rows of eight piles. All other piles in the rows and eight reserves below hold one open card each. The other 72 cards are the stock.",
        objective: "Set all Aces aside and fill the rows: each pile of the first row goes from Two to Five, Eight and Jack, of the second from Three to Six, Nine and Queen, and of the third from Four to Seven, Ten and King, in suit.",
        stock: "Press the stock to deal one card onto each reserve. You can only do that while there is no gap in the three rows. There is no redeal.",
        moves: &[
            "An Ace goes to the Aces, wherever it lies on top.",
            "An empty place in a row takes only a card of the rank that starts this row. A card that lies in the wrong row can move to a place in its own.",
            "Two cards in the rows can change places if both come to the right row.",
            "Build each pile up in suit by threes, from the rank of its row. A pile that starts with another rank takes no cards.",
            "An empty reserve takes any single card.",
        ],
        tip: "A reserve that is empty can take a card from the wrong row, but the gap it leaves has to be filled before you can deal.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "rank steps", "rows", "no redeal"],
    navigation: Navigation::Piles,
});
