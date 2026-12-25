use super::builders::{home, link};
use super::two_way::{finished, table, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("precedence", "Precedence", None);

pub fn precedence() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::Waste(2), []);
    let ranks = Rank::ALL.into_iter().rev().zip(0..8);
    let down = link(RankStep::DescendingWrap, SuitRule::Any);
    spec.zones
        .extend(ranks.map(|(rank, at)| home(at.into(), rank, down, 13, (at, 0))));
    spec.deal.push(DealStep::RanksToPiles {
        role: ZoneRole::Foundation,
        ranks: vec![Rank::King],
    });
    spec.home_order = Some(HomeOrder::LeftToRight);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, precedence, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Eight foundations that open one after the other, each a rank below the last.",
        layout: "A King starts the first of eight foundations. The other 103 cards are the stock.",
        objective: "Fill all eight foundations with thirteen cards each. They go down in rank whatever the suits, with the King after the Ace.",
        stock: "Press the stock to turn one card. You can turn the waste over twice.",
        moves: &[
            "The foundations start with King, Queen, Jack, 10, 9, 8, 7 and 6, from left to right. Each one can start only when the one before it has a card.",
            "Only the top card of the waste can be played.",
        ],
        tip: "Start the foundations as early as you can. When a card fits on two of them, play it where the next card is still to come soon.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "strict order", "two redeals", "no columns"],
    navigation: Navigation::Piles,
})
.also_called(&["Order of Precedence", "Succession"]);
