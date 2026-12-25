use crate::games::klondike::table::{with_reserves, Feed, Table, ALTERNATING};
use crate::games::prelude::*;
use ZoneRole::{Reserve, Tableau};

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
