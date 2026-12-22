//! The seven-row pyramid of overlapping cards.

use crate::engine::{Layout, ZoneId, ZoneRole, ZoneSpec};

pub(super) fn add_pyramid(zones: &mut Vec<ZoneSpec>) {
    let first_cell = zones.len() as u16;
    let cell = |row: u16, col: u16| ZoneId(first_cell + row * (row + 1) / 2 + col);
    for row in 0..7u16 {
        for col in 0..=row {
            let covers = if row < 6 {
                vec![cell(row + 1, col), cell(row + 1, col + 1)]
            } else {
                vec![]
            };
            zones.push(
                ZoneSpec::new(
                    format!("pyramid{}-{}", row + 1, col + 1),
                    ZoneRole::Pyramid,
                    Layout::Pile,
                    ((6 - row + 2 * col) as u8, row as u8 + 1),
                )
                .capacity(1)
                .blocked_by(covers),
            );
        }
    }
}
