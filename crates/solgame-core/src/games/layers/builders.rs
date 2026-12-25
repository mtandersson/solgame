//! Rows of columns that lie across each other.

use crate::engine::registry::{BoardProfile, BuiltinIdentity, DesktopProfile, Grid};
use crate::engine::{EmptyAccepts, GameSpec, ZoneId, ZoneRole};
use crate::games::klondike::table::Table;

pub(super) const DESKTOP: DesktopProfile = DesktopProfile {
    board: BoardProfile::Grid(Grid::Layers),
    ..DesktopProfile::DEFAULT
};

pub(super) const DROP: &str = "A column that is all that lies on a card may go down onto that card, if it fits there. The whole column has to go.";
pub(super) const COVERED: &str =
    "A card can only be played once no card of the next row lies on it any more.";

/// Lay the columns of `table` in rows of these widths, each row on the one before.
/// Only the columns of the first row can be filled again.
pub(super) fn layers(identity: BuiltinIdentity, widths: &[u8], table: Table) -> GameSpec {
    let mut spec = table.spec(identity);
    spec.drops_down = true;
    let widest = widths.iter().copied().max().unwrap_or(0);
    let places = widths.iter().zip(1..).flat_map(|(&width, row)| {
        // In half columns, with every row in the middle.
        (0..width).map(move |i| (widest - width + 2 * i, row))
    });
    let columns = spec.zones_of(ZoneRole::Tableau);
    let placed: Vec<(ZoneId, (u8, u8))> = columns.into_iter().zip(places).collect();
    for &(zone, (x, row)) in &placed {
        let on_top = placed
            .iter()
            .filter(|&&(_, (other, above))| above == row + 1 && other.abs_diff(x) == 1);
        let covers = on_top.map(|&(cover, _)| cover).collect();
        let zone = &mut spec.zones[zone.index()];
        zone.grid = (x, row);
        zone.blocked_by = covers;
        if row > 1 {
            zone.empty_override = Some(EmptyAccepts::None);
        }
    }
    for (home, column) in spec.zones_of(ZoneRole::Foundation).into_iter().zip(0..) {
        spec.zones[home.index()].grid = (column, 0);
    }
    spec
}
