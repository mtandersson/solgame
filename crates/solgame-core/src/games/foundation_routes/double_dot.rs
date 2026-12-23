use std::sync::Arc;

use super::builders::link;
use super::two_way::{columns, finished, kind, onto_columns, table, Supply, BY_TWO};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, MaxRun, MoveRule, RankStep, SuitRule, ZoneRole};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-dot", "Double Dot", None);

pub fn double_dot() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let down = link(RankStep::DescendingByTwoWrap, SuitRule::Any);
    let mut spec = table(
        IDENTITY,
        1,
        Supply::Rows,
        [
            kind(1, Rank::Ace, BY_TWO, 13).only([Suit::Clubs, Suit::Spades]),
            kind(1, Rank::Two, BY_TWO, 13).only([Suit::Diamonds, Suit::Hearts]),
        ],
    );
    columns(&mut spec, 8, 8, 1, 1);
    spec.rules.push(MoveRule {
        max_run: MaxRun::Unlimited,
        run: down,
        ..onto_columns(Tableau, down, EmptyAccepts::Any)
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_dot, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "One deck by twos: up on the foundations and down on the columns.",
        layout: "The black Aces and the red Twos start the foundations. Eight columns hold one open card each, and the other 40 cards are the stock.",
        tip: "Odd and even cards never meet on a column until a run passes the Ace or the Two, so keep columns for both.",
        objective: "Build the four foundations up two ranks at a time, in suit: the black ones from Ace to Queen, the red ones from Two to King. An Ace comes after a Queen, and a Two after a King.",
..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["one deck", "rank steps", "stock rows"],
    navigation: Navigation::Piles,
});
