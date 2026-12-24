use super::hours::hours;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("german-clock", "German Clock", None);

pub fn german_clock() -> Arc<GameSpec> {
    let mut spec = hours(IDENTITY);
    spec.home_order = Some(HomeOrder::SuitsAlike);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, german_clock, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ClockFace),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Dial in which every hour gets its suits in the same order.",
        layout: "Thirteen empty foundations form a clock: Ace to Queen at the hours one to twelve, and the King in the middle. The whole deck is the stock.",
        objective: "Bring all 52 cards to the clock, with four cards of the right rank at every hour and the Kings in the middle. The suits come in the same order at every hour.",
        stock: "Press the stock to turn one card. You can turn the waste over once.",
        moves: &[
            "The top card of the waste can go to the foundation of its rank. The colours must change with every card.",
            "The first card sets the first suit for the whole clock. The first foundation to get a second, third or fourth card sets that suit for the others.",
            "Cards do not come back from the clock.",
        ],
        tip: "You choose the order of the suits. Wait with the first card until you have seen which suits come early.",
    },
    difficulty: Difficulty::Hard,
    tags: &["clock face", "one redeal", "same order"],
    navigation: Navigation::Piles,
})
.also_called(&["Die Uhr"]);
