use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, ZoneRole};
use crate::games::freecell::table::{Table, ALTERNATING, UP_SUITED_WRAP};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("castles-end", "Castle’s End", None);

pub fn castles_end() -> Arc<GameSpec> {
    let open = |role| DealStep::RoundRobin {
        role,
        face_up: true,
    };
    Table {
        reserves: 2,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Reserve,
                face_up: true,
            },
            open(ZoneRole::Tableau),
        ],
        build: Link {
            rank: RankStep::AdjacentWrap,
            ..ALTERNATING
        },
        max_run: MaxRun::OneWithEmptyBuffers,
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::SharedFoundationBase,
        ..Table::new(1, 10, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, castles_end, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Choose the first rank of the foundations, and build both ways in alternating colours.",
        layout: "Ten open columns have five cards each. The other two cards are the reserve. All four foundations are empty.",
        tip: "Look for a rank with several cards near the ends of their columns before you send the first card home.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open tableau", "two in reserve", "choose the base"],
    navigation: Navigation::Piles,
});
