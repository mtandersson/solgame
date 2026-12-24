use std::sync::Arc;

use super::builders::link;
use super::two_way::{columns, finished, onto_columns, table, Kind, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, MoveRule, RankStep, SuitRule, ZoneRole};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("grandfathers-clock", "Grandfather's Clock", None);

/// The foundation at each hour, from one o'clock. The Two to the King start round
/// the clock from five o'clock, in hearts, spades, diamonds and clubs by turns.
fn hours() -> impl Iterator<Item = Kind> {
    let suits = [Suit::Hearts, Suit::Spades, Suit::Diamonds, Suit::Clubs];
    (1..=12_usize).map(move |hour| {
        let from_five = (hour + 7) % 12;
        let first = from_five + 2;
        Kind {
            first: Rank::ALL[first - 1],
            step: RankStep::AscendingWrap,
            // Up to the card that shows the hour.
            cards: ((hour + 13 - first) % 13 + 1) as u8,
            suits: vec![suits[from_five % 4]],
            dealt: true,
        }
    })
}

pub fn grandfathers_clock() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = table(IDENTITY, 1, Supply::None, hours());
    columns(&mut spec, 8, 8, 5, 5);
    let down = link(RankStep::Descending, SuitRule::Any);
    spec.rules.push(MoveRule {
        max_run: MaxRun::OneWithEmptyBuffers,
        run: down,
        ..onto_columns(Tableau, down, EmptyAccepts::Any)
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grandfathers_clock, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ClockFace), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Set the clock: build the twelve foundations until each shows its own hour.",
        layout: "Twelve foundations stand round a clock face. The Two of hearts lies at five o'clock, and the cards after it follow the hours up to the King at four. Eight columns hold five open cards each.",
        tip: "Cards that show an hour go home last, so bury them rather than the low steps on the way there.",
        objective: "Build each foundation up in suit until its top card shows the hour where it stands: Jack for eleven, Queen for twelve and Ace for one. The Ace comes after the King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["clock face", "open cards", "twelve foundations", "no stock"],
    navigation: Navigation::Piles,
});
