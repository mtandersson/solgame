use std::sync::Arc;

use super::builders::link;
use super::two_way::{columns, finished, onto_columns, table, up_and_down, Kind, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, MaxRun, MoveRule, RankStep, SuitRule, ZoneRole,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fifteen", "Fifteen", None);

pub fn fifteen() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = table(IDENTITY, 2, Supply::None, up_and_down().map(Kind::empty));
    columns(&mut spec, 15, 15, 7, 7);
    if let Some(DealStep::Heights { heights, .. }) = spec.deal.last_mut() {
        heights[14] = 6;
    }
    let near = link(RankStep::Adjacent, SuitRule::Same);
    spec.rules.push(MoveRule {
        max_run: MaxRun::OneWithEmptyBuffers,
        run: near,
        ..onto_columns(Tableau, near, EmptyAccepts::Any)
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fifteen, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Both decks open in fifteen columns that build up or down in suit.",
        layout: "Fourteen columns hold seven open cards each, and the last one holds six. The foundations start empty.",
        tip: "With both ways to build, a run can be turned around on an empty column. Clear one early and keep it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "up or down", "all cards open"],
    navigation: Navigation::Piles,
});
