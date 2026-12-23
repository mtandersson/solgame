use std::sync::Arc;

use super::builders::link;
use super::two_way::{
    at_most, columns, filled_from, finished, onto_columns, table, up_and_down, Kind, Supply,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("grandfather", "Grandfather", None);

pub fn grandfather() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Waste};
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(1),
        up_and_down().map(Kind::empty),
    );
    columns(&mut spec, 20, 10, 1, 1);
    at_most(&mut spec, 2);
    let any = link(RankStep::Any, SuitRule::Any);
    spec.rules.push(onto_columns(Waste, any, EmptyAccepts::Any));
    spec.refill = filled_from(Stock, None);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, grandfather, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Twenty piles of at most two cards, and foundations that go both ways.",
        layout: "Twenty columns in two rows hold one open card each. The other 84 cards are the stock, and the foundations start empty.",
        tip: "Cover a card only with one that will go home before it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "two-card columns", "one redeal"],
    navigation: Navigation::Piles,
});
