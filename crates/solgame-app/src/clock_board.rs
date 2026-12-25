//! Foundations round a clock face, with the columns to its right (Grandfather's
//! Clock) or the stock and waste to its left (Dial). A thirteenth foundation stands
//! in the middle.

use crate::large_board::{Piles, Row, ASPECT, MAX_CARD_WIDTH};
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, ZoneRole};
use std::f32::consts::TAU;

/// Share of the table's width that the clock takes.
const FACE: f32 = 0.46;
/// And in a game without columns.
const FACE_ALONE: f32 = 0.6;
/// Share of the width for the stock and waste, where there are columns too.
const STRIP: f32 = 0.1;
/// Widest card for the height of the clock: the four on each side must not touch.
const CARD_OF_HEIGHT: f32 = 0.145;

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let mut piles = Piles {
        slots: vec![Rect::default(); spec.zones.len()],
        floors: vec![area.bottom(); spec.zones.len()],
    };
    let columns = spec.zones_of(ZoneRole::Tableau);
    let share = if columns.is_empty() { FACE_ALONE } else { FACE };
    let supply = [ZoneRole::Stock, ZoneRole::Waste];
    let has_supply = supply.iter().any(|&role| spec.first_of(role).is_some());
    // Beside columns the stock and the waste need a strip of their own.
    let strip = if has_supply && !columns.is_empty() {
        area.w * STRIP
    } else {
        0.
    };
    let face = Rect::new(area.x + strip, area.y, (area.w - strip) * share, area.h);
    let beside = Rect::new(face.right(), area.y, area.right() - face.right(), area.h);
    let widest = (area.h * CARD_OF_HEIGHT)
        .min(if strip > 0. { strip / 1.2 } else { f32::MAX })
        .min(face.w * if columns.is_empty() { 0.145 } else { 0.14 })
        .min(MAX_CARD_WIDTH);
    let mut w = widest;
    if !columns.is_empty() {
        // More than eight would be too narrow in one row.
        let rows = columns.len().div_ceil(8);
        let per_row = columns.len().div_ceil(rows);
        let row = Row::fit(beside, per_row as f32, widest);
        let height = area.h / rows as f32;
        for (i, zone) in columns.into_iter().enumerate() {
            let top = area.y + (i / per_row) as f32 * height;
            piles.slots[zone.index()] = row.at((i % per_row) as f32, top);
            piles.floors[zone.index()] = top + height;
        }
        w = row.card;
    }
    let h = w * ASPECT;
    let margin = 16.;
    let (across, down) = (
        (face.w - w) / 2. - margin,
        ((face.h - h) / 2. - margin / 2.).min((face.w - w) / 2. * 1.25),
    );
    let center = face.center();
    for (i, zone) in spec.zones_of(ZoneRole::Foundation).into_iter().enumerate() {
        if i == 12 {
            let y = face.y + margin / 2. + down;
            piles.slots[zone.index()] = Rect::new(center.x - w / 2., y, w, h);
            continue;
        }
        // The first foundation stands at one o'clock.
        let angle = (i + 1) as f32 / 12. * TAU;
        piles.slots[zone.index()] = Rect::new(
            center.x + angle.sin() * across - w / 2.,
            face.y + margin / 2. + h / 2. + down - angle.cos() * down - h / 2.,
            w,
            h,
        );
    }
    for (i, zone) in supply
        .iter()
        .flat_map(|&role| spec.zones_of(role))
        .enumerate()
    {
        let x = if strip > 0. { area.x } else { face.x - 2. * w };
        piles.slots[zone.index()] = Rect::new(x, area.y + margin / 2. + i as f32 * h * 1.2, w, h);
    }
    // The clock's sides are rounder than its half of the table.
    if let Some(all) = piles.slots.iter().copied().reduce(|a, b| a.combine_with(b)) {
        let aside = area.center().x - all.center().x;
        for slot in &mut piles.slots {
            slot.x += aside;
        }
    }
    piles
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::registry;

    #[test]
    fn no_pile_touches_another_at_any_window_shape() {
        let games = ["grandfathers-clock", "dial", "big-ben"];
        let shapes = [(1000., 547.), (1700., 547.), (1000., 1100.), (1300., 600.)];
        for (id, (w, h)) in games.iter().flat_map(|&id| shapes.map(|shape| (id, shape))) {
            let spec = registry::lookup_str(id).unwrap().spec();
            let area = Rect::new((1000. - w) / 2., 84., w, h);
            let slots = arrange(spec, area).slots;
            for (i, a) in slots.iter().enumerate() {
                assert!(a.x >= area.x && a.right() <= area.right(), "{w}x{h}: {a:?}");
                assert!(
                    a.y >= area.y && a.bottom() <= area.bottom(),
                    "{w}x{h}: {a:?}"
                );
                assert!(slots[..i].iter().all(|b| !a.overlaps(b)), "{w}x{h}: {i}");
            }
        }
    }
}
