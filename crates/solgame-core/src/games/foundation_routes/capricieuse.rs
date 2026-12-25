use super::builders::link;
use super::two_way::{columns, finished, onto_columns, table, up_and_down, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("capricieuse", "Capricieuse", None);

pub fn capricieuse() -> Arc<GameSpec> {
    let mut spec = table(IDENTITY, 2, Supply::None, up_and_down());
    columns(&mut spec, 12, 12, 8, 8);
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.rules.push(onto_columns(
        ZoneRole::Tableau,
        link(RankStep::Adjacent, SuitRule::Same),
        EmptyAccepts::Any,
    ));
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![8; 12],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        faces: GatherFaces::Open,
        first: None,
    });
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, capricieuse, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Both ways in suit, and two chances to gather the columns and deal them again.",
        layout: "One Ace and one King of each suit start the foundations. The other 96 cards form twelve open columns of eight.",
        stock: "You may redeal (D) twice, at any time. The columns are gathered from left to right, each from its bottom card, and dealt out again without a shuffle, one card to each of the twelve columns in turn.",
        tip: "The order is kept in a redeal, so long runs are torn apart. Play them home first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "up or down", "same suit", "two redeals"],
    navigation: Navigation::Piles,
});
