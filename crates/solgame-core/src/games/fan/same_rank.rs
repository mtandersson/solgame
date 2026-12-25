//! Fans that take cards of the same rank, with foundations that go up in suit.

use super::redealt::Redealt;
use crate::games::prelude::*;

/// `deal` also has to say where the Aces go. Single cards move.
pub(super) fn same_rank(
    identity: BuiltinIdentity,
    columns: u8,
    rows: u8,
    capacity: Option<u8>,
    empty: EmptyAccepts,
    deal: Vec<DealStep>,
) -> GameSpec {
    let mut spec = Redealt {
        onto: Link::ANY.step(RankStep::Equal),
        aces_home: false,
        ..Redealt::new(1, columns, rows, deal)
    }
    .spec(identity);
    // Most of these games have no redeal.
    spec.zones.retain(|zone| zone.role != Stock);
    for zone in &mut spec.zones {
        if zone.role == Tableau {
            zone.capacity = capacity;
        }
    }
    for rule in &mut spec.rules {
        if rule.to == Tableau {
            rule.empty = empty;
        }
    }
    spec
}
