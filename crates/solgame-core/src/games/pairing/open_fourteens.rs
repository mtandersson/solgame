//! Fourteen Out with more decks.

use std::sync::Arc;

use super::fourteen_out::fourteen_out;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::{GameId, GameSpec, Layout, ZoneRole, ZoneSpec};
use crate::games::large::{columns, finish};

/// Open piles of these heights, `across` in each row.
pub(super) fn open_fourteens(
    identity: BuiltinIdentity,
    decks: u8,
    heights: Vec<u8>,
    across: u8,
) -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(fourteen_out());
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    spec.decks = decks;
    spec.zones.retain(|zone| zone.role != ZoneRole::Tableau);
    spec.zones.extend((0..heights.len() as u8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i % across, 1 + i / across),
        )
    }));
    let tallest = heights.iter().copied().max().unwrap_or(0);
    spec.deal = vec![columns(heights, tallest)];
    finish(spec)
}
