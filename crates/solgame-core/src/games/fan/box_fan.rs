use std::sync::Arc;

use super::builders::playable_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("box-fan", "Box Fan", None);
pub const BOX_FAN: &str = IDENTITY.key;

pub fn box_fan() -> Arc<GameSpec> {
    let mut game = playable_fan(IDENTITY, false);
    let spec = Arc::make_mut(&mut game);
    spec.zones
        .retain(|z| z.role != ZoneRole::Tableau || z.grid.1 * 9 + z.grid.0 < 16);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Tableau)
        .enumerate()
    {
        zone.grid = (2 + (i % 4) as u8, (i / 4) as u8);
    }
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .enumerate()
    {
        zone.grid = (6, i as u8);
    }
    spec.deal = vec![
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        },
        DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![3; 16],
            face_up_tail: 3,
        },
    ];
    spec.validate().expect("valid Box Fan");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    box_fan,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::StockLattice { fan_height: 128 }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Fans,
        rules: RuleText {
            summary: "Build four suited foundations from the exposed fans.",
            layout: "Sixteen open fans of three cards form a square. All four Aces start at home.",
            tip: "Save a vacant fan for a King.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["fans", "foundation building"],
        navigation: Navigation::Piles,
    },
);
