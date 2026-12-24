//! Two-deck cell games with a stock, where half of the homes build down.

use std::sync::Arc;

use super::table::{Table, SAME_SUIT};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

use ZoneRole::{Cell, Foundation, Stock, Tableau};

/// Eight cells with one card each and open columns of four. The stock deals four
/// cards at a time to every column.
pub(super) fn table(columns: u8) -> Table {
    Table {
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(2, columns, 8)
    }
}

pub(super) fn with_stock(table: Table, identity: BuiltinIdentity, cells: DealStep) -> GameSpec {
    let mut spec = table.spec(identity);
    for (i, home) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == Foundation)
        .enumerate()
    {
        // The stock stands to the left of the homes.
        home.grid.0 += 2;
        if i >= 4 {
            home.empty_override = Some(EmptyAccepts::Rank(Rank::King));
            home.onto_override = Some(SAME_SUIT);
        }
    }
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    spec.deal = vec![
        cells,
        DealStep::BatchEach {
            role: Tableau,
            count: 4,
            face_up: true,
        },
        DealStep::Rest {
            role: Stock,
            face_up: false,
        },
    ];
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::AllowFinalPartial,
        per_pile: 4,
        redeals: 0,
    });
    // Where two homes of a suit meet, cards pass from one to the other.
    let home = *spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (Cell, Foundation))
        .expect("cards go home from the cells");
    // A card gains nothing by changing cells.
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Cell, Cell));
    spec.rules.push(MoveRule {
        from: Foundation,
        ..home
    });
    spec
}

pub(super) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    super::cell_builders::finish(spec)
}
