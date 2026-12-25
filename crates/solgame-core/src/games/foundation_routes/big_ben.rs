use super::builders::link;
use super::grandfathers_clock::hours;
use super::two_way::{columns, finished, onto_columns, table, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-ben", "Big Ben", None);

pub fn big_ben() -> Arc<GameSpec> {
    use ZoneRole::{Tableau, Waste};
    let suits = [Suit::Clubs, Suit::Hearts, Suit::Spades, Suit::Diamonds];
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), hours(9, suits));
    columns(&mut spec, 12, 6, 3, 3);
    let down = link(RankStep::DescendingWrap, SuitRule::Same);
    for source in [Tableau, Waste] {
        let rule = onto_columns(source, down, EmptyAccepts::None);
        spec.rules.push(rule);
    }
    spec.course = Some(Course::TopsUp);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_ben, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ClockFace),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Set a clock with two decks, while the stock keeps twelve columns at three cards.",
        layout: "Twelve foundations stand round a clock face. The Two of clubs lies at nine o'clock, and the cards after it follow the hours up to the King of diamonds at eight. Twelve columns hold three open cards each. The other 56 cards are the stock.",
        objective: "Build each foundation up in suit until its top card shows the hour where it stands: Jack for eleven, Queen for twelve and Ace for one. The Ace comes after the King.",
        stock: "Press the stock when a column has fewer than three cards, and all short columns get cards until they have three. If none is short, one card goes to the waste. There is no redeal.",
        moves: &[
            "The top card of a column and the top card of the waste can go to a foundation.",
            "Build the columns down in suit, one card at a time. A King can go on an Ace.",
            "An empty column can only be filled from the stock.",
        ],
        tip: "The stock tops up the short columns first. Play from several columns before you press it, so that more of its cards land on the table and fewer on the waste.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "clock face", "twelve columns", "no redeal"],
    navigation: Navigation::Piles,
})
.also_called(&["Father Time"]);
