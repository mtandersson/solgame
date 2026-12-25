use super::gallery::parade;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-parade", "Big Parade", None);

pub fn big_parade() -> Arc<GameSpec> {
    parade(IDENTITY, 3)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_parade, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Gallery),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Royal Parade with three decks and twelve piles in each row.",
        layout: "Three rows of twelve piles hold one open card each, and so does a row of twelve reserves below. The other 108 cards are the stock.",
        objective: "Set all Aces aside and fill the rows: each pile of the first row goes from Two to Five, Eight and Jack, of the second from Three to Six, Nine and Queen, and of the third from Four to Seven, Ten and King, in suit.",
        stock: "Press the stock to deal one card onto each reserve. There is no redeal.",
        moves: &[
            "An Ace goes to the Aces, wherever it lies on top.",
            "An empty place in a row takes only a card of the rank that starts this row. A card that lies in the wrong row can move to a place in its own.",
            "Two cards in the rows can change places if both come to the right row.",
            "Build each pile up in suit by threes, from the rank of its row. A pile that starts with another rank takes no cards.",
            "An empty reserve gets a card from the stock at once. No other card goes there.",
        ],
        tip: "Let two cards change places as soon as you can. Both piles can then be built on, and no gap has been used up.",
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "rank steps", "rows", "no redeal"],
    navigation: Navigation::Piles,
});
