use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Link, RankStep, ZoneRole};
use crate::games::freecell::table::{Table, SAME_SUIT};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("beleaguered-fortress", "Beleaguered Fortress", None);

pub fn beleaguered_fortress() -> Arc<GameSpec> {
    use ZoneRole::{Reserve, Tableau};
    Table {
        reserves: 12,
        build: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        deal: vec![
            DealStep::Heights {
                role: Tableau,
                heights: vec![5; 8],
                face_up_tail: 9,
            },
            DealStep::OneEach {
                role: Reserve,
                face_up: true,
            },
        ],
        ..Table::new(1, 8, 0)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, beleaguered_fortress, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Eight short columns and a reserve of twelve open cards.",
        layout: "Eight columns hold five open cards each. The other twelve cards form the open reserve.",
        tip: "A reserve card can wait. Bring it out when it joins two runs or goes home.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open reserve", "same suit", "up or down"],
    navigation: Navigation::Piles,
});
