//! Tables with a shape of their own (a braid, a casket, a well): every pile stands
//! where its rules put it, in halves of a card across and quarters of a card down.

use crate::large_board::{Piles, Row, ASPECT, MAX_CARD_WIDTH, ROW_GAP};
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, Layout};

/// How far a column at the bottom reaches past its first card, in card heights.
const COLUMN: f32 = 1.25;

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let places: Vec<(f32, f32)> = spec
        .zones
        .iter()
        .map(|zone| (f32::from(zone.grid.0) / 2., f32::from(zone.grid.1) / 4.))
        .collect();
    let fans = |at: usize| spec.zones[at].layout == Layout::FanDown;
    // The next pile under this one, if any.
    let below = |at: usize| {
        let (x, y) = places[at];
        let under = places.iter().filter(|(other, _)| (other - x).abs() < 0.9);
        under
            .map(|&(_, line)| line)
            .filter(|&line| line > y + 0.9)
            .reduce(f32::min)
    };
    let across = places.iter().fold(0., |most: f32, place| most.max(place.0)) + 1.;
    let down = (0..places.len()).fold(1., |most: f32, at| {
        let column = if fans(at) && below(at).is_none() {
            COLUMN
        } else {
            0.
        };
        most.max(places[at].1 + 1. + column)
    });
    let tallest = (area.h - (down - 1.) * ROW_GAP) / down;
    let row = Row::fit(area, across, (tallest / ASPECT).min(MAX_CARD_WIDTH));
    let line = row.card * ASPECT + ROW_GAP;
    let mut piles = Piles {
        slots: Vec::new(),
        floors: Vec::new(),
    };
    for (at, &(x, y)) in places.iter().enumerate() {
        piles.slots.push(row.at(x, area.y + y * line));
        let floor = below(at).map_or(area.bottom(), |under| area.y + under * line - ROW_GAP);
        piles.floors.push(floor);
    }
    piles
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_core::engine::registry::{entries, BoardProfile, Grid};

    #[test]
    fn piles_that_do_not_cover_each_other_stay_apart_and_on_the_table() {
        for (width, height) in [(1024., 547.), (640., 547.), (2200., 547.), (1024., 1100.)] {
            let area = Rect::new(0., 84., width, height);
            for entry in entries() {
                let spec = entry.spec();
                if entry.metadata().desktop.board != BoardProfile::Grid(Grid::Placed) {
                    continue;
                }
                let piles = arrange(spec, area);
                for (i, slot) in piles.slots.iter().enumerate() {
                    let id = entry.id();
                    assert!(slot.x >= area.x && slot.right() <= area.right(), "{id}");
                    assert!(slot.bottom() <= area.bottom() + 0.01, "{id}");
                    assert!(piles.floors[i] >= slot.bottom() - 0.01, "{id}: {i}");
                    let covers = |a: usize, b: usize| {
                        let blocked = &spec.zones[a].blocked_by;
                        blocked.iter().any(|cover| cover.index() == b)
                    };
                    let in_tree = !spec.zones[i].blocked_by.is_empty();
                    for (j, other) in piles.slots.iter().enumerate().skip(i + 1) {
                        let tree = in_tree && spec.zones[j].role == spec.zones[i].role;
                        assert!(
                            tree || covers(i, j) || !slot.overlaps(other),
                            "{id}: {i} and {j}"
                        );
                    }
                }
            }
        }
    }
}
