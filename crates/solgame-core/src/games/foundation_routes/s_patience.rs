use std::sync::Arc;

use super::builders::link;
use super::two_way::{
    columns, finished, kind, onto_columns, table, whatever_the_suits, Kind, Supply,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule, ZoneRole::Waste};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("s-patience", "S Patience", None);

pub fn s_patience() -> Arc<GameSpec> {
    let kinds = Rank::ALL.map(|first| Kind {
        suits: vec![Suit::Clubs],
        ..kind(1, first, RankStep::AscendingWrap, 8).empty()
    });
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), kinds);
    whatever_the_suits(&mut spec, &Rank::ALL);
    columns(&mut spec, 2, 2, 0, 0);
    let anything = link(RankStep::Any, SuitRule::Any);
    spec.rules
        .push(onto_columns(Waste, anything, EmptyAccepts::Any));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, s_patience, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Thirteen foundations, one for each rank, and two heaps for what does not fit.",
        layout: "One card of each rank starts thirteen foundations, from Ace to King. Two columns start empty. The other 91 cards are the stock.",
        tip: "Keep one heap for ranks that will be wanted late, and never cover a card with one that goes home after it.",
        objective: "Build each of the thirteen foundations up to eight cards, whatever the suits. The Ace comes after the King.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "thirteen foundations", "single pass"],
    navigation: Navigation::Piles,
}).also_called(&["Letter S"]);
