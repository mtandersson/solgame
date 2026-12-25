//! Three rows of piles that take a few cards each (Picture Gallery), over a row of
//! reserves that can grow long. The stock, the waste and the Aces stand at the right.

use crate::large_board::{Piles, Row, ASPECT, MAX_CARD_WIDTH, ROW_GAP};
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, ZoneRole};

/// Height of a row for the height of a card: a pile shows an edge of three cards.
const PILE: f32 = 1.36;
/// And of the reserves.
const RESERVE: f32 = 2.2;
/// Places that the piles at the right take, with the gap before them.
const ASIDE: f32 = 1.3;

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let mut piles = Piles {
        slots: vec![Rect::default(); spec.zones.len()],
        floors: vec![area.bottom(); spec.zones.len()],
    };
    let reserves = spec.zones_of(ZoneRole::Reserve);
    let gallery = spec.zones_of(ZoneRole::Tableau);
    let place = |zone: usize| spec.zones[zone].grid;
    let across = |zones: &[solgame_core::engine::ZoneId]| {
        let columns = zones.iter().map(|zone| f32::from(place(zone.index()).0));
        columns.fold(0., f32::max) + 1.
    };
    let length = across(&gallery);
    let rows = gallery.iter().map(|zone| place(zone.index()).1).max();
    let rows = f32::from(rows.unwrap_or(1));
    let below = if reserves.is_empty() { 0. } else { RESERVE };
    let tallest = (area.h - rows * ROW_GAP) / (rows * PILE + below);
    let widest = (tallest / ASPECT).min(MAX_CARD_WIDTH);
    let row = Row::fit(area, length + ASIDE, widest);
    let height = (area.h - rows * ROW_GAP) * PILE / (rows * PILE + below) + ROW_GAP;

    for zone in gallery {
        let (column, line) = place(zone.index());
        let top = area.y + f32::from(line - 1) * height;
        piles.slots[zone.index()] = row.at(column.into(), top);
        piles.floors[zone.index()] = top + height - ROW_GAP;
    }
    for (i, zone) in reserves.into_iter().enumerate() {
        piles.slots[zone.index()] = row.at(i as f32, area.y + rows * height);
    }
    let aside = [ZoneRole::Stock, ZoneRole::Waste, ZoneRole::Foundation];
    let aside = aside.into_iter().flat_map(|role| spec.zones_of(role));
    for (i, zone) in aside.enumerate() {
        piles.slots[zone.index()] = row.at(length + ASIDE - 1., area.y + i as f32 * height);
    }
    piles
}
