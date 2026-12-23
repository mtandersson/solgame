use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, RankStep};
use crate::games::spider::table::{Finish, Table, ALTERNATING, KINGS_ONLY, LOOSE};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yukon-kings", "Yukon Kings", None);

pub fn yukon_kings() -> Arc<GameSpec> {
    let columns = [(1, 1), (6, 5), (7, 5), (8, 5), (9, 5), (10, 5), (11, 5)];
    Table {
        onto: Link {
            rank: RankStep::DescendingWrap,
            ..ALTERNATING
        },
        run: LOOSE,
        empty: KINGS_ONLY,
        finish: Finish::Columns(ALTERNATING),
        ..Table::spider(1, columns.into())
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yukon_kings, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 500 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon without foundations: sort the whole deck on the columns.",
        layout: "Seven columns hold one, six, seven, eight, nine, ten and eleven cards. The last five of each are open, and so is the single card.",
        tip: "Turn up the hidden cards first. A King on an Ace is only a resting place: in the end each King needs a column of its own.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["no foundations", "loose groups"],
    navigation: Navigation::Piles,
});
