//! Miss Milligan and its relatives: every deal from the stock lays one open card
//! on each column.

use crate::engine::*;
use crate::games::klondike::table::{Feed, Table, ALTERNATING, SAME_SUIT};
use crate::Rank;

use ZoneRole::{Cell, Foundation, Stock, Tableau};

/// Columns that start with one open card each.
pub(super) fn single_cards(decks: u8, columns: u8, empty: EmptyAccepts) -> Table {
    Table {
        opening: vec![DealStep::one_each(Tableau)],
        empty,
        ..Table::new(decks, columns, Feed::Rows)
    }
}

/// A place for one card or run that opens when the stock has run out.
pub(super) fn add_pocket(spec: &mut GameSpec) {
    let stock = spec.first_of(Stock).expect("the rows come from a stock");
    let pocket = ZoneSpec::new("pocket", Cell, Layout::FanDown, (0, 2)).opens_after(stock);
    spec.zones.push(pocket);
    set_aside(spec, MaxRun::Unlimited, MaxRun::WholeRun);
}

pub(super) fn add_cells(spec: &mut GameSpec, count: u8) {
    spec.zones.extend(
        ZoneSpec::row("cell", Cell, Layout::Pile, count, (0, 2)).map(|cell| cell.capacity(1)),
    );
    set_aside(spec, MaxRun::One, MaxRun::One);
}

/// Cards go from the columns to an empty cell, and from there to a column or home.
fn set_aside(spec: &mut GameSpec, into: MaxRun, out: MaxRun) {
    let build = *spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (Tableau, Tableau))
        .expect("columns are built");
    let up_in_suit = SAME_SUIT.step(RankStep::Ascending);
    spec.rules.extend([
        MoveRule {
            to: Cell,
            max_run: into,
            onto: ALTERNATING.step(RankStep::Never),
            empty: EmptyAccepts::Any,
            ..build
        },
        MoveRule {
            from: Cell,
            max_run: out,
            ..build
        },
        MoveRule {
            from: Cell,
            to: Foundation,
            max_run: out,
            // A run from the columns never goes up in suit, so it cannot go home.
            run: up_in_suit,
            onto: up_in_suit,
            empty: EmptyAccepts::Rank(Rank::Ace),
        },
    ]);
}
