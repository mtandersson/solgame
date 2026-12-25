//! Open columns of growing length beside a bouquet with all other cards.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::games::klondike::table::{open_staircase, Feed, Table};

pub(super) fn territory(
    identity: BuiltinIdentity,
    columns: u8,
    empty: EmptyAccepts,
) -> Arc<GameSpec> {
    let flowers = 52 - columns * (columns + 1) / 2;
    let feed = Feed::Reserves {
        count: flowers,
        cards: 1,
    };
    let mut spec = Table {
        opening: open_staircase(),
        empty,
        ..Table::new(1, columns, feed)
    }
    .spec(identity);
    // Every card is dealt at the start.
    spec.deal_row = None;
    spec.deal
        .retain(|step| !matches!(step, DealStep::Rest { .. }));
    spec.zones.retain(|zone| zone.role != ZoneRole::Stock);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Reserve {
            zone.layout = Layout::Pile;
            zone.capacity = Some(1);
        }
    }
    spec.finish()
}
