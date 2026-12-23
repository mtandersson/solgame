use std::sync::Arc;

use super::builders::link;
use super::two_way::{at_most, columns, finished, onto_columns, table, up_and_down, Kind, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("father", "Father", None);

pub fn father() -> Arc<GameSpec> {
    use ZoneRole::Waste;
    let mut spec = table(
        IDENTITY,
        2,
        Supply::Waste(1),
        up_and_down().map(Kind::empty),
    );
    columns(&mut spec, 12, 12, 1, 1);
    at_most(&mut spec, 2);
    let any = link(RankStep::Any, SuitRule::Any);
    spec.rules.push(onto_columns(Waste, any, EmptyAccepts::Any));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, father, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Grandfather with only twelve piles, and gaps that you fill yourself.",
        layout: "Twelve columns hold one open card each. The other 92 cards are the stock, and the foundations start empty.",
        tip: "Keep a few places open. A card that goes home from a column with one card gives you two places back.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "two-card columns", "one redeal"],
    navigation: Navigation::Piles,
});
