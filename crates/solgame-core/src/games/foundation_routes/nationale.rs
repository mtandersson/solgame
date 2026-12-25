use super::builders::link;
use super::two_way::{columns, finished, onto_columns, table, up_and_down, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nationale", "Nationale", None);

pub fn nationale() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::None, up_and_down());
    columns(&mut spec, 12, 12, 8, 8);
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::AdjacentWrap, SuitRule::Same),
        EmptyAccepts::Any,
    ));
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, nationale, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Twelve open columns that build both ways, on foundations that do the same.",
        layout: "One Ace and one King of each suit start the foundations. The other 96 cards form twelve open columns of eight.",
        tip: "Turn a run round by moving it card by card to another column. Either end may then be the one a foundation wants.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "up or down", "same suit", "all cards open"],
    navigation: Navigation::Piles,
});
