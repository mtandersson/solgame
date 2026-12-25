use crate::games::klondike::table::{equal, with_cells, Feed, Table};
use crate::games::prelude::*;
use crate::games::shapes::builders::{column, lay_out, row};

/// Eight open columns, single cards, and a stock that turns up the next card only when
/// the one before has been played.
pub(super) fn one_at_a_time(height: u8) -> Table {
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(0),
    };
    Table {
        opening: equal(8, height, height),
        max_run: MaxRun::One,
        ..Table::new(2, 8, feed)
    }
}

/// Three side piles with room for this many cards. Only they and the waste fill empty
/// columns, and only cells for a single card take any from the columns.
pub(super) fn with_side_piles(table: Table, identity: BuiltinIdentity, room: u8) -> GameSpec {
    let mut spec = table.spec(identity);
    with_cells(&mut spec, 3, room);
    if room > 1 {
        spec.rules
            .retain(|rule| (rule.from, rule.to) != (Tableau, Cell));
    }
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Tableau) {
        rule.empty = match rule.from {
            Tableau => EmptyAccepts::None,
            _ => EmptyAccepts::Any,
        };
    }
    for zone in &mut spec.zones {
        match zone.role {
            Waste => {
                zone.capacity = Some(1);
                zone.layout = Layout::Pile;
            }
            Cell => zone.layout = Layout::Pile,
            _ => {}
        }
    }
    lay_out(&mut spec, Stock, row(1, (0., 0.)));
    lay_out(&mut spec, Waste, row(1, (1., 0.)));
    lay_out(&mut spec, Cell, column(3, (0.5, 1.5)));
    lay_out(&mut spec, Foundation, row(8, (2.5, 0.)));
    lay_out(&mut spec, Tableau, row(8, (2.5, 1.25)));
    spec
}

/// Two decks with the foundations on top and the columns in two rows of `wide`.
pub(super) fn in_rows(spec: &mut GameSpec, wide: u8) {
    lay_out(spec, Stock, row(1, (0., 0.)));
    lay_out(spec, Waste, row(1, (1., 0.)));
    lay_out(spec, Foundation, row(8, (2.5, 0.)));
    let left = 2.5 + f32::from(8 - wide) / 2.;
    let places = row(wide, (left, 1.25)).chain(row(wide, (left, 3.25)));
    lay_out(spec, Tableau, places);
}

/// Two decks to be sorted into packs: open columns that build up by `onto`, a waste, and
/// no foundations.
pub(super) fn packs(
    identity: BuiltinIdentity,
    columns: u8,
    redeals: u8,
    onto: Link,
    max_run: MaxRun,
    win: WinRule,
) -> GameSpec {
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(redeals),
    };
    let mut spec = Table {
        opening: equal(columns, 1, 1),
        onto,
        run: onto,
        max_run,
        empty: EmptyAccepts::Any,
        ..Table::new(2, columns, feed)
    }
    .spec(identity);
    spec.zones.retain(|zone| zone.role != Foundation);
    spec.rules.retain(|rule| rule.to != Foundation);
    spec.win = win;
    spec
}
