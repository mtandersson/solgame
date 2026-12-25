use super::carousel::wheel;
use super::two_way::finished;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("great-wheel", "Great Wheel", None);

pub fn great_wheel() -> Arc<GameSpec> {
    let mut spec = wheel(IDENTITY, 2, 8);
    spec.builds_last = true;
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, great_wheel, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Carousel where the columns stay as they are until the stock is empty.",
        layout: "The two decks have no Kings. Eight columns hold four open cards each. The other 64 cards are the stock.",
        objective: "Build eight foundations up from Two to Queen and eight from Three to Jack, two ranks at a time and in suit. All eight Aces go on one more foundation, red and black in turn.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "The top card of a column and the top card of the waste can go to a foundation.",
            "An empty column gets four cards from the top of the waste, or from the stock if the waste is empty.",
            "There is no building on the columns until the stock is empty. From then on, build down in suit, one card at a time. A column that nothing is left to fill takes any card.",
        ],
        tip: "Aces of one colour get stuck when the last ones buried share it. Keep the two colours in step.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "rank steps", "no kings", "single pass"],
    navigation: Navigation::Piles,
});
