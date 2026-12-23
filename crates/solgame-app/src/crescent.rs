//! Crescent's table: columns in an arc that opens upwards, with the foundations
//! inside it. The columns in the middle start lower, so every one of them can
//! still grow downwards.

use crate::large_board::{Piles, Row, ASPECT, CARD_WIDTH, LONG_COLUMN, MAX_CARD_WIDTH, ROW_GAP};
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, ZoneRole};

/// Foundations in each of the two rows inside the arc.
const HOMES_ACROSS: usize = 4;
/// Space between the foundations and the button to their left, in columns.
const BESIDE: f32 = 0.4;

/// How deep the arc is at `place`, from 0 at its ends to 1 in the middle.
fn depth(place: f32, middle: f32) -> f32 {
    1. - ((place - middle) / middle).powi(2)
}

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let columns = spec.zones_of(ZoneRole::Tableau);
    let homes = spec.zones_of(ZoneRole::Foundation);
    let places = columns.len() as f32;
    let middle = (places - 1.) / 2.;
    let first_home = middle - (HOMES_ACROSS as f32 - 1.) / 2.;
    // The arc must clear the lower row where its outermost card ends.
    let clear = depth(first_home - 1., middle);

    let growth = (area.h / 547.).max(1.);
    // Two rows of homes, the longest column and its last card.
    let rows = 2. / clear + 1.;
    let tallest = (area.h - 2. * ROW_GAP / clear - LONG_COLUMN) / rows;
    let widest = (CARD_WIDTH * growth)
        .min(MAX_CARD_WIDTH)
        .min(tallest / ASPECT);
    let row = Row::fit(area, places, widest);
    let line = row.card * ASPECT + ROW_GAP;
    let deepest = 2. * line / clear;

    let mut piles = Piles {
        slots: vec![Rect::default(); spec.zones.len()],
        floors: vec![area.bottom(); spec.zones.len()],
    };
    for (i, zone) in columns.iter().enumerate() {
        let place = i as f32;
        piles.slots[zone.index()] = row.at(place, area.y + deepest * depth(place, middle));
    }
    for (i, zone) in homes.iter().enumerate() {
        let place = first_home + (i % HOMES_ACROSS) as f32;
        let y = area.y + (i / HOMES_ACROSS) as f32 * line;
        piles.slots[zone.index()] = row.at(place, y);
    }
    if let Some(turn) = spec.first_of(ZoneRole::Stock) {
        piles.slots[turn.index()] = row.at(first_home - 1. - BESIDE, area.y);
    }
    piles
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::registry;

    #[test]
    fn no_two_piles_overlap_and_the_ends_are_highest() {
        for (width, height) in [(1000., 547.), (1400., 547.), (1000., 900.), (760., 547.)] {
            let area = Rect::new(0., 84., width, height);
            for id in ["crescent", "crescent-four"] {
                let spec = registry::lookup_str(id).unwrap().spec().clone();
                let piles = arrange(&spec, area);
                for (i, a) in piles.slots.iter().enumerate() {
                    assert!(
                        a.x >= area.x && a.right() <= area.right() && a.bottom() < area.bottom()
                    );
                    for b in &piles.slots[i + 1..] {
                        assert!(
                            a.intersect(*b).is_none(),
                            "{id} {width}x{height}: {a:?} {b:?}"
                        );
                    }
                }
                let tops: Vec<_> = spec
                    .zones_of(ZoneRole::Tableau)
                    .iter()
                    .map(|zone| piles.slots[zone.index()].y)
                    .collect();
                assert!(tops[..8].windows(2).all(|pair| pair[0] < pair[1]));
                assert!((0..8).all(|i| (tops[i] - tops[15 - i]).abs() < 0.01));
            }
        }
    }
}
