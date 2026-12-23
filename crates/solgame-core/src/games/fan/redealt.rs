//! Fans that are gathered and dealt out again: relatives of Cruel and of
//! La Belle Lucie with other sizes, build rules and redeals.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::games::klondike::table::{homes_first, validated, Feed, Table, SAME_SUIT};
use crate::Rank;

use ZoneRole::{Stock, Tableau};

pub(super) struct Redealt {
    pub(super) decks: u8,
    pub(super) columns: u8,
    /// The columns stand in this many rows.
    pub(super) rows: u8,
    pub(super) onto: Link,
    pub(super) max_run: MaxRun,
    /// The Aces start the foundations.
    pub(super) aces_home: bool,
    /// How the columns are dealt.
    pub(super) deal: Vec<DealStep>,
}

/// Fans dealt again in the same order, as often as that changes something.
pub(super) fn in_order(batch: u8, top_first: bool) -> Vec<DealStep> {
    vec![DealStep::OrderedFans { batch, top_first }]
}

impl Redealt {
    /// Build down in suit, one card at a time.
    pub(super) fn new(decks: u8, columns: u8, rows: u8, deal: Vec<DealStep>) -> Self {
        Self {
            decks,
            columns,
            rows,
            onto: SAME_SUIT,
            max_run: MaxRun::One,
            aces_home: true,
            deal,
        }
    }

    pub(super) fn spec(self, identity: BuiltinIdentity) -> GameSpec {
        let mut spec = Table {
            opening: if self.aces_home {
                homes_first(Rank::Ace, self.decks, self.deal)
            } else {
                self.deal
            },
            onto: self.onto,
            run: self.onto,
            max_run: self.max_run,
            empty: EmptyAccepts::None,
            ..Table::new(self.decks, self.columns, Feed::Nothing)
        }
        .spec(identity);
        let wide = self.columns.div_ceil(self.rows);
        for zone in &mut spec.zones {
            if zone.role == Tableau {
                let column = zone.grid.0;
                zone.grid = (column % wide, column / wide + 1);
            }
        }
        // Without a deal from the stock its place holds the redeal button.
        let stock = ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0));
        spec.zones.push(stock);
        spec
    }

    pub(super) fn build(self, identity: BuiltinIdentity) -> Arc<GameSpec> {
        validated(self.spec(identity))
    }
}
