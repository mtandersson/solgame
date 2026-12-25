use super::gallery::grip;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("devils-grip", "Devil's Grip", None);

pub fn devils_grip() -> Arc<GameSpec> {
    grip(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, devils_grip, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Gallery),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Three rows of runs by threes, where whole piles change places to get to their own row.",
        layout: "The two decks have no Aces. Three rows of eight piles hold one open card each. The other 72 cards are the stock.",
        objective: "Fill the rows: each pile of the first row goes from Two to Five, Eight and Jack, of the second from Three to Six, Nine and Queen, and of the third from Four to Seven, Ten and King, in suit.",
        stock: "Turn three cards at a time to the waste. Only the top one can be played. You can turn the waste over as often as you like.",
        moves: &[
            "Build up in suit by threes in any row. The end of a run can move together.",
            "Two piles can change places if at least one of them comes to its own row. A pile in its own row stays there.",
            "An empty place is filled at once from the waste, or from the stock if the waste is empty.",
        ],
        tip: "A new Two, Three or Four only comes into the rows when a place is emptied. Make a gap while the right card lies on the waste.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "no aces", "rank steps", "rows", "unlimited redeals"],
    navigation: Navigation::Piles,
});
