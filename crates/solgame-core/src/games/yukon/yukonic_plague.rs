use crate::games::prelude::*;
use crate::games::spider::table::{Table, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("yukonic-plague", "Yukonic Plague", None);

pub fn yukonic_plague() -> Arc<GameSpec> {
    let columns = vec![(1, 1), (4, 2), (5, 3), (6, 4), (7, 5), (8, 6), (8, 6)];
    let beside = columns.len() as u8;
    let mut spec = Table {
        onto: ALTERNATING,
        reserves: 1,
        ..Table::russian(1, columns)
    }
    .spec(IDENTITY);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Reserve {
            zone.grid = (beside, 1);
            zone.layout = Layout::FanDown;
            zone.capacity = None;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, yukonic_plague, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon with thirteen cards waiting in a reserve.",
        layout: "Seven columns start with 1, 4, 5, 6, 7, 8 and 8 cards. The first is open; the others hide two cards each. The thirteen open cards beside them are the reserve.",
        tip: "You see the whole reserve from the start. Prepare the columns for the cards that come next.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "alternating colours", "reserve"],
    navigation: Navigation::Piles,
});
