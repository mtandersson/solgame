use super::builders::{in_suit, row, Shape};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Tableau, Waste};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("twelve-sleeping-maids", "Twelve Sleeping Maids", None);

pub fn twelve_sleeping_maids() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(2, (10.5, 1.25), (10.5, 2.75));
    shape.homes(Rank::King, RankStep::AscendingWrap, 13, row(8, (2., 1.25)));
    shape.piles("maid", Reserve, Layout::Pile, row(12, (0., 0.)));
    shape.piles("column", Tableau, Layout::FanDown, row(8, (2., 2.25)));
    shape.deal(Reserve, vec![4; 12], 0);
    shape.deal(Tableau, vec![1; 8], 1);
    let down = in_suit(RankStep::Descending);
    shape.singles(&[Tableau, Waste, Reserve], Tableau, down, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste, Reserve]);
    shape.runs_between_columns();
    shape.0.wakes_reserves = true;
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, twelve_sleeping_maids, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "An empty column wakes the first of twelve sleeping piles.",
        layout: "Twelve piles of four hidden cards, the maids, lie at the top. Eight columns start with one open card each. The other 48 cards are the stock.",
        objective: "Build the foundations up in suit from King over Ace to Queen.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "Build the columns down in suit. Runs in suit move together, and an empty column takes any card or run.",
            "While a column is empty, the top card of the first maid from the left turns up. It can go to a column or a foundation, and stays open until it does.",
            "The next maid wakes when the first pile is used up.",
        ],
        tip: "Empty a column as early as you can, and take several cards from the maids before you fill it.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserve", "hidden cards", "two redeals"],
    navigation: Navigation::Piles,
});
