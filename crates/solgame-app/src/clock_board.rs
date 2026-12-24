//! Grandfather's Clock: twelve foundations round a clock face, and the columns
//! to its right.

use crate::large_board::{Piles, Row, ASPECT, MAX_CARD_WIDTH};
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, ZoneRole};
use std::f32::consts::TAU;

/// Share of the table's width that the clock takes.
const FACE: f32 = 0.46;
/// Widest card for the height of the clock: the four on each side must not touch.
const CARD_OF_HEIGHT: f32 = 0.145;

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let mut piles = Piles {
        slots: vec![Rect::default(); spec.zones.len()],
        floors: vec![area.bottom(); spec.zones.len()],
    };
    let columns = spec.zones_of(ZoneRole::Tableau);
    let face = Rect::new(area.x, area.y, area.w * FACE, area.h);
    let beside = Rect::new(face.right(), area.y, area.w - face.w, area.h);
    let widest = (area.h * CARD_OF_HEIGHT)
        .min(face.w * 0.17)
        .min(MAX_CARD_WIDTH);
    let row = Row::fit(beside, columns.len() as f32, widest);
    for (i, zone) in columns.into_iter().enumerate() {
        piles.slots[zone.index()] = row.at(i as f32, area.y);
    }
    let (w, h) = (row.card, row.card * ASPECT);
    let margin = 16.;
    let (across, down) = (
        (face.w - w) / 2. - margin,
        ((face.h - h) / 2. - margin / 2.).min((face.w - w) / 2. * 1.25),
    );
    let center = face.center();
    for (i, zone) in spec.zones_of(ZoneRole::Foundation).into_iter().enumerate() {
        // The first foundation stands at one o'clock.
        let angle = (i + 1) as f32 / 12. * TAU;
        piles.slots[zone.index()] = Rect::new(
            center.x + angle.sin() * across - w / 2.,
            face.y + margin / 2. + h / 2. + down - angle.cos() * down - h / 2.,
            w,
            h,
        );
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
        let entry = registry::lookup_str("grandfathers-clock").unwrap();
        let spec = entry.spec();
        for (w, h) in [(1000., 547.), (1700., 547.), (1000., 1100.), (1300., 600.)] {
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
