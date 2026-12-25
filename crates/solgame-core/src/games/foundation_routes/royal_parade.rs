use super::gallery::parade;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-parade", "Royal Parade", None);

pub fn royal_parade() -> Arc<GameSpec> {
    parade(IDENTITY, 2)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_parade, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Gallery),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Fill three rows with runs that go by threes, where two cards can change places.",
        layout: "Three rows of eight piles hold one open card each, and so does a row of eight reserves below. The other 72 cards are the stock.",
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
    tags: &["two decks", "rank steps", "rows", "no redeal"],
    navigation: Navigation::Piles,
})
.also_called(&["Hussars", "Financier", "Cavalcade"]);
