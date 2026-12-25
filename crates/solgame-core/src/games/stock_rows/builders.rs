use crate::games::klondike::table::{play_from_reserves, with_reserves, Feed, Table, ALTERNATING};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

/// Ten columns that rise to the middle, and this many open cards that only leave for
/// the foundations.
pub(super) fn rising(identity: BuiltinIdentity, reserve: u8) -> Arc<GameSpec> {
    let mut spec = Table {
        opening: vec![DealStep::Heights {
            role: Tableau,
            heights: vec![1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            face_up_tail: 1,
        }],
        ..Table::new(2, 10, Feed::Rows)
    }
    .spec(identity);
    if let Some(row) = &mut spec.deal_row {
        row.width = DealRowWidth::SkipKingRuns(ALTERNATING);
    }
    with_reserves(&mut spec, 1, reserve);
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Reserve, Tableau));
    spec.finish()
}

/// A hidden card above each of the first seven foundations, which turns up once that
/// one is full.
pub(super) fn lock_reserves(spec: &mut GameSpec) {
    let role = ZoneRole::Reserve;
    let homes = spec.zones_of(ZoneRole::Foundation);
    let locked = ZoneSpec::row("reserve", role, Layout::Pile, 7, (0, 0));
    spec.zones.extend(locked.zip(homes).map(|(mut lock, home)| {
        lock.sleeps_until = Some((home, 13));
        lock
    }));
    let face_up = false;
    spec.deal.insert(0, DealStep::OneEach { role, face_up });
    play_from_reserves(spec);
    lay_out(spec, role, row(7, (0., 0.)));
    lay_out(spec, ZoneRole::Foundation, row(8, (0., 1.)));
    lay_out(spec, ZoneRole::Tableau, row(8, (0., 2.25)));
    lay_out(spec, ZoneRole::Stock, row(1, (9., 0.)));
    lay_out(spec, ZoneRole::Waste, row(1, (9., 1.)));
}
