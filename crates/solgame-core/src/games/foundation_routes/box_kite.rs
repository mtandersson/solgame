use std::sync::Arc;

use super::builders::link;
use super::two_way::{columns, finished, onto_columns, table, up_and_down, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, RankStep, SuitRule, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("box-kite", "Box Kite", None);

pub fn box_kite() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = table(IDENTITY, 2, Supply::None, up_and_down());
    columns(&mut spec, 12, 12, 8, 1);
    spec.rules.push(onto_columns(
        Tableau,
        link(RankStep::AdjacentWrap, SuitRule::Any),
        EmptyAccepts::None,
    ));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, box_kite, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Twelve deep columns that build up or down, and foundations that go both ways.",
        layout: "One Ace and one King of each suit start the foundations. Twelve columns hold eight cards each, and only the top one is open.",
        tip: "An empty column is lost, so uncover hidden cards all over the table instead of clearing one column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "up or down", "hidden cards"],
    navigation: Navigation::Piles,
});
