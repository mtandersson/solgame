//! Rows of piles that build by threes from a rank of their own.

use std::sync::Arc;

use super::builders::{home, link, one, stock_game};
use super::two_way::{filled_from, finished, reserves, table, Supply};
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::Rank;

use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

pub(super) const BY_THREE: RankStep = RankStep::AscendingByThree;

/// Three rows with a place for each run of four cards, all dealt one card.
pub(super) fn rows_of_pictures(spec: &mut GameSpec, starts: [Rank; 3], gallery: Gallery) {
    let length = 4 * spec.decks;
    // Column by column, so that the first three places start the three rows.
    spec.zones.extend((0..3 * length).map(|at| {
        let row = at % 3;
        let name = format!("tableau{}", at + 1);
        ZoneSpec::new(name, Tableau, Layout::FanDown, (at / 3, row + 1))
            .capacity(4)
            .empty_override(EmptyAccepts::Rank(starts[usize::from(row)]))
    }));
    spec.win = WinRule::Gallery(gallery);
}

pub(super) fn one_card_each(spec: &mut GameSpec, already: usize) {
    let mut heights = vec![1; spec.zones_of(Tableau).len()];
    heights[..already].fill(0);
    spec.deal.push(DealStep::Heights {
        role: Tableau,
        heights,
        face_up_tail: 1,
    });
}

fn over_reserves(
    identity: BuiltinIdentity,
    decks: u8,
    starts: [Rank; 3],
    trades: Trades,
) -> GameSpec {
    let mut spec = table(identity, decks, Supply::Rows, []);
    let aces = link(RankStep::Equal, SuitRule::Any);
    let mut shared = home(0, Rank::Ace, aces, 4 * decks, (1, 0));
    shared.name = "aces".into();
    spec.zones.push(shared);
    let gallery = Gallery {
        builds_anywhere: false,
        trades,
    };
    rows_of_pictures(&mut spec, starts, gallery);
    for from in [Tableau, Reserve] {
        spec.rules
            .push(one(from, Tableau, link(BY_THREE, SuitRule::Same)));
    }
    let row = spec.deal_row.as_mut().expect("dealt in rows");
    row.to = Reserve;
    spec
}

/// An empty reserve gets a card from the stock at once.
fn refilled(spec: &mut GameSpec) {
    spec.refill = Some(RefillRule {
        count: 1,
        from: Stock,
        to: Reserve,
        fallback: None,
    });
}

/// Any single card goes to an empty reserve.
fn open_reserves(spec: &mut GameSpec) {
    for from in [Tableau, Reserve] {
        spec.rules
            .push(one(from, Reserve, link(RankStep::Never, SuitRule::Any)));
    }
}

/// Fours above Threes above Twos, and once the stock is empty, reserves for any card.
pub(super) fn pictures(identity: BuiltinIdentity, decks: u8) -> Arc<GameSpec> {
    let starts = [Rank::Four, Rank::Three, Rank::Two];
    let mut spec = over_reserves(identity, decks, starts, Trades::Never);
    one_card_each(&mut spec, 0);
    reserves(&mut spec, 4 * decks, 1, 1);
    refilled(&mut spec);
    open_reserves(&mut spec);
    finished(spec)
}

const PARADE: [Rank; 3] = [Rank::Two, Rank::Three, Rank::Four];

/// Twos above Threes above Fours, where two cards can change places.
pub(super) fn parade(identity: BuiltinIdentity, decks: u8) -> Arc<GameSpec> {
    let mut spec = over_reserves(identity, decks, PARADE, Trades::BothRight);
    one_card_each(&mut spec, 0);
    reserves(&mut spec, 4 * decks, 1, 1);
    refilled(&mut spec);
    finished(spec)
}

/// As a parade that starts with one right card in each row. Gaps have to be filled
/// before the next deal, and reserves stay empty unless they are `open` for any card.
pub(super) fn reel(identity: BuiltinIdentity, decks: u8, open: bool) -> Arc<GameSpec> {
    let mut spec = over_reserves(identity, decks, PARADE, Trades::BothRight);
    spec.deal.push(DealStep::RanksToPiles {
        role: Tableau,
        ranks: PARADE.to_vec(),
    });
    one_card_each(&mut spec, PARADE.len());
    reserves(&mut spec, 4 * decks, 1, 1);
    let row = spec.deal_row.as_mut().expect("dealt in rows");
    row.require_no_empty = true;
    if open {
        open_reserves(&mut spec);
    }
    finished(spec)
}

/// Without Aces and reserves. Runs are built in any row, and piles change places as
/// long as one of them comes to the right row.
pub(super) fn grip(identity: BuiltinIdentity) -> Arc<GameSpec> {
    let mut spec = stock_game(identity, 2, 0);
    spec.zones.retain(|zone| zone.role != Foundation);
    spec.left_out = vec![Rank::Ace];
    spec.stock = Some(StockPolicy {
        draw: 3,
        redeals: Redeals::Unlimited,
    });
    let gallery = Gallery {
        builds_anywhere: true,
        trades: Trades::OneRight,
    };
    rows_of_pictures(&mut spec, PARADE, gallery);
    one_card_each(&mut spec, 0);
    spec.deal.push(DealStep::REST);
    let up = link(BY_THREE, SuitRule::Same);
    spec.rules.push(one(Waste, Tableau, up));
    spec.rules.push(MoveRule {
        max_run: MaxRun::Unlimited,
        run: up,
        ..one(Tableau, Tableau, up)
    });
    spec.refill = filled_from(Waste, Some(Stock));
    spec.finish()
}
