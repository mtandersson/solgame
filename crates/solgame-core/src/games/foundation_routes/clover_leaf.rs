use std::sync::Arc;

use super::builders::link;
use super::two_way::{columns, finished, kind, onto_columns, table, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule, ZoneRole};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("clover-leaf", "Clover Leaf", None);

pub fn clover_leaf() -> Arc<GameSpec> {
    let mut spec = table(
        IDENTITY,
        1,
        Supply::None,
        [
            kind(1, Rank::Ace, RankStep::Ascending, 13).only([Suit::Diamonds, Suit::Hearts]),
            kind(1, Rank::King, RankStep::Descending, 13).only([Suit::Clubs, Suit::Spades]),
        ],
    );
    columns(&mut spec, 16, 8, 3, 3);
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::EitherRank(Rank::Ace, Rank::King),
    ));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, clover_leaf, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Sixteen fans that build up or down in suit, with red suits going up and black ones down.",
        layout: "The red Aces and the black Kings start the foundations. Two rows of eight fans of three open cards hold the rest.",
        tip: "Build a fan the opposite way from its foundation. Then its cards come off in order.",
        objective: "Build the two red foundations up from Ace to King and the two black ones down from King to Ace, all in suit.",
..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["one deck", "up or down", "same suit"],
    navigation: Navigation::Piles,
});
