use super::hours::hours;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dial", "Dial", None);

pub fn dial() -> Arc<GameSpec> {
    hours(IDENTITY).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dial, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ClockFace),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Bring four cards of each rank to their hour, red and black by turns.",
        layout: "Thirteen empty foundations form a clock: Ace to Queen at the hours one to twelve, and the King in the middle. The whole deck is the stock.",
        objective: "Bring all 52 cards to the clock, with four cards of the right rank at every hour and the Kings in the middle.",
        stock: "Press the stock to turn one card. You can turn the waste over once.",
        moves: &[
            "The top card of the waste can go to the foundation of its rank, if it is empty or its top card has the other colour.",
            "Cards do not come back from the clock.",
        ],
        tip: "There is little to decide. Hold a card back only when another card of its rank and colour would then find no place.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["clock face", "one redeal", "quick"],
    navigation: Navigation::Piles,
});
