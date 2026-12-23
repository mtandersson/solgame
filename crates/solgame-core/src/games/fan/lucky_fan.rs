use std::sync::Arc;

use super::free_fan::free_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameId, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lucky-fan", "Lucky Fan", None);

pub fn lucky_fan() -> Arc<GameSpec> {
    let mut game = free_fan();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.deal = vec![DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: [vec![3; 16], vec![2; 2]].concat(),
        face_up_tail: 3,
    }];
    spec.rules.retain(|rule| rule.from != ZoneRole::Foundation);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Tableau {
            zone.capacity = Some(3);
        }
    }
    spec.validate().expect("valid Lucky Fan");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, lucky_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Free Fan where no fan may hold more than three cards.",
        layout: "Sixteen open fans of three cards and two of two, with two empty cells.",
        tip: "A full fan takes nothing more, so play its top card before you count on the one below.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["fans", "free cells", "three-card capacity"],
    navigation: Navigation::Piles,
});
