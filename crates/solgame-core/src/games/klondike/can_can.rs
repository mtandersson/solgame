use super::table::{with_reserves, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("can-can", "Can Can", None);

pub fn can_can() -> Arc<GameSpec> {
    let heights = [vec![4; 10], vec![3; 3]].concat();
    let mut spec = Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights,
            face_up_tail: 4,
        }],
        ..Table::new(1, 13, Feed::Nothing)
    }
    .spec(IDENTITY);
    with_reserves(&mut spec, 3, 1);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Reserve {
            zone.layout = Layout::Pile;
            zone.capacity = Some(1);
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    can_can,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Klondike,
        rules: RuleText {
            summary: "Raglan with thirteen short columns and three reserve cards.",
            layout: "Ten open columns of four cards, three of three, and three open reserve cards.",
            tip: "Only Kings fill a gap, so first look for the columns that a King can leave.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["open tableau", "three reserve cards", "Kings in gaps"],
        navigation: Navigation::Piles,
    },
);
