use super::carousel::wheel;
use super::two_way::finished;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("greater-wheel", "Greater Wheel", None);

pub fn greater_wheel() -> Arc<GameSpec> {
    let mut spec = wheel(IDENTITY, 4, 12);
    spec.builds_last = true;
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, greater_wheel, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Great Wheel with four decks and twelve columns.",
        layout: "The four decks have no Kings. Twelve columns hold six open cards each. The other 120 cards are the stock.",
        objective: "Build sixteen foundations up from Two to Queen and sixteen from Three to Jack, two ranks at a time and in suit. All sixteen Aces go on one more foundation, red and black in turn.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "The top card of a column and the top card of the waste can go to a foundation.",
            "An empty column gets six cards from the top of the waste, or from the stock if the waste is empty.",
            "There is no building on the columns until the stock is empty. From then on, build down in suit, one card at a time. A column that nothing is left to fill takes any card.",
        ],
        tip: "Aces of one colour get stuck when the last ones buried share it. Keep the two colours in step.",
    },
    difficulty: Difficulty::Hard,
    tags: &["four decks", "rank steps", "no kings", "single pass"],
    navigation: Navigation::Piles,
});
