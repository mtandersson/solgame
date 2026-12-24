use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, MaxRun, ZoneRole};
use crate::games::klondike::table::{homes_first, Feed, Table};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("martha", "Martha", None);

pub fn martha() -> Arc<GameSpec> {
    let row = |face_up| DealStep::OneEach {
        role: ZoneRole::Tableau,
        face_up,
    };
    Table {
        opening: homes_first(
            Rank::Ace,
            1,
            vec![row(false), row(true), row(false), row(true)],
        ),
        max_run: MaxRun::OneToEmpty,
        empty: EmptyAccepts::Any,
        ..Table::new(1, 12, Feed::Nothing)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, martha, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Move whole runs in alternating colours, but only one card into a gap.",
        layout: "The four Aces start the foundations. Twelve columns have four cards each, every other one hidden.",
        tip: "Empty a column early: a run that cannot move whole can go there card by card if you have several gaps.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["half hidden", "alternating colours", "runs"],
    navigation: Navigation::Piles,
});
