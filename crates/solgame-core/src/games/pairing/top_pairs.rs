//! Open columns whose top cards pair by rank, built on Nestor.

use std::sync::Arc;

use super::nestor::nestor;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::{DealStep, GameSpec, Layout, RefillRule, ZoneRole, ZoneSpec};

#[derive(Clone, Copy)]
pub(super) enum Supply {
    None,
    OpenReserves(u8),
    HiddenRefill,
}

pub(super) fn top_pairs(
    identity: BuiltinIdentity,
    heights: &[u8],
    exposed: u8,
    supply: Supply,
) -> Arc<GameSpec> {
    use ZoneRole::{Discard, Reserve, Stock, Tableau};
    let mut spec = Arc::unwrap_or_clone(nestor());
    spec.rename(identity);
    spec.zones = heights
        .iter()
        .enumerate()
        .map(|(i, _)| {
            ZoneSpec::new(
                format!("tableau{}", i + 1),
                Tableau,
                Layout::FanDown,
                (i as u8, 1),
            )
        })
        .collect();
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: heights.to_vec(),
        face_up_tail: exposed,
    }];
    let pair = spec.pair.as_mut().expect("equal-rank pairing");
    pair.from = vec![Tableau];
    let discard_column = match supply {
        Supply::None => 0,
        Supply::OpenReserves(count) => {
            spec.zones.extend(
                ZoneSpec::row("reserve", Reserve, Layout::Pile, count, (0, 0))
                    .map(|reserve| reserve.capacity(1)),
            );
            spec.deal.push(DealStep::one_each(Reserve));
            pair.from.push(Reserve);
            count
        }
        Supply::HiddenRefill => {
            // A stock role can refill a column without exposing the next
            // source card. No StockPolicy means it cannot be drawn by hand.
            spec.zones
                .push(ZoneSpec::new("hidden-supply", Stock, Layout::Pile, (0, 0)));
            spec.deal.push(DealStep::REST);
            spec.refill = Some(RefillRule::one(Stock, Tableau));
            spec.flip_exposed = true;
            1
        }
    };
    spec.zones.push(ZoneSpec::new(
        "discard",
        Discard,
        Layout::Pile,
        (discard_column, 0),
    ));
    spec.finish()
}
