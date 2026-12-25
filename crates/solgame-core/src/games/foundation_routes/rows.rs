//! Tables that get their cards in rows, onto places that hide or lock some of them.

use std::sync::Arc;

use super::two_way::{dealt_again, filled_from, finished, table, up_and_down, Kind, Supply};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;

use ZoneRole::{Foundation, Reserve, Stock, Tableau};

const LENGTH: u8 = 10;
const ROWS: u8 = 6;

/// Single cards in rows of ten. Each needs a gap above or below it to leave.
pub(super) fn rows_of_ten(identity: BuiltinIdentity, refills: bool) -> Arc<GameSpec> {
    let mut spec = table(identity, 2, Supply::Rows, up_and_down());
    spec.zones[0].grid = (LENGTH, 0);
    for (at, home) in spec.zones_of(Foundation).into_iter().enumerate() {
        spec.zones[home.index()].grid = (LENGTH + at as u8 / 4, 1 + at as u8 % 4);
    }
    let first = spec.zones.len() as u16;
    let length = u16::from(LENGTH);
    spec.zones.extend((0..ROWS * LENGTH).map(|at| {
        let place = (at % LENGTH, at / LENGTH);
        let zone = ZoneSpec::new(format!("tableau{}", at + 1), Tableau, Layout::Pile, place);
        let zone = zone.capacity(1);
        if place.1 == 0 || place.1 == ROWS - 1 {
            return zone;
        }
        let own = first + u16::from(at);
        zone.locked_by(vec![ZoneId(own - length), ZoneId(own + length)])
    }));
    let mut heights = vec![0; usize::from(ROWS * LENGTH)];
    heights[..usize::from(LENGTH)].fill(1);
    spec.deal.push(DealStep::Heights {
        role: Tableau,
        heights,
        face_up_tail: 1,
    });
    let row = spec.deal_row.as_mut().expect("dealt in rows");
    row.width = DealRowWidth::GapsThenRow(LENGTH);
    if refills {
        spec.refill = filled_from(Stock, None);
    }
    finished(spec)
}

/// Four piles with a hidden reserve on each side, gathered and dealt again three times.
pub(super) fn between_reserves(identity: BuiltinIdentity, homes: [Kind; 2]) -> Arc<GameSpec> {
    let mut spec = table(identity, 2, Supply::Rows, homes);
    super::two_way::columns(&mut spec, 4, 4, 1, 1);
    spec.zones.extend((0..2).map(|side| {
        let name = format!("reserve{}", side + 1);
        ZoneSpec::new(name, Reserve, Layout::FanDown, (side, 1))
    }));
    spec.deal.push(DealStep::BatchEach {
        role: Reserve,
        count: 1,
        face_up: false,
    });
    dealt_again(&mut spec, 3);
    let gather = spec.gather.as_mut().expect("just set");
    gather.order = GatherOrder::RowsFromRight;
    // The first row goes to the reserves too.
    gather.heights = vec![0; 4];
    let row = spec.deal_row.as_mut().expect("dealt in rows");
    row.width = DealRowWidth::BetweenReserves;
    spec.loose_reserves = true;
    finished(spec)
}
