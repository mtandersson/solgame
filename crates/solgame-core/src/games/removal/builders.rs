//! Pyramids of overlapping cards, and the pairing games played on them.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    DealRowRule, DealRowWidth, DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule,
    Redeals, SingleRemoval, StockPolicy, WinRule, ZoneId, ZoneRole, ZoneSpec,
};
use crate::Rank;

pub(super) fn add_pyramid(zones: &mut Vec<ZoneSpec>) {
    add_rows(zones, "pyramid", 7, (0, 1));
}

/// A pyramid of this many rows. `at` is the left edge of its widest row, in half
/// cards, and the row of its tip.
pub(in crate::games) fn add_rows(zones: &mut Vec<ZoneSpec>, name: &str, rows: u8, at: (u8, u8)) {
    let first_cell = zones.len() as u16;
    let cell = |row: u16, col: u16| ZoneId(first_cell + row * (row + 1) / 2 + col);
    for row in 0..rows {
        for col in 0..=row {
            let (below, left) = (u16::from(row) + 1, u16::from(col));
            let covers = if row + 1 < rows {
                vec![cell(below, left), cell(below, left + 1)]
            } else {
                vec![]
            };
            zones.push(
                ZoneSpec::new(
                    format!("{name}{}-{}", row + 1, col + 1),
                    ZoneRole::Pyramid,
                    Layout::Pile,
                    (at.0 + rows - 1 - row + 2 * col, at.1 + row),
                )
                .capacity(1)
                .blocked_by(covers),
            );
        }
    }
}

/// A pyramid that stands on its tip, so that the single last card covers two.
pub(super) fn add_triangle(zones: &mut Vec<ZoneSpec>, rows: u8) {
    for row in 0..rows {
        let (across, first) = (rows - row, zones.len() as u16);
        for col in 0..across {
            // The next row lies on the gaps between the cards of this one.
            let covers = [col.checked_sub(1), (col + 1 < across).then_some(col)];
            zones.push(
                ZoneSpec::new(
                    format!("triangle{}-{}", row + 1, col + 1),
                    ZoneRole::Pyramid,
                    Layout::Pile,
                    (row + 2 * col, row + 1),
                )
                .capacity(1)
                .blocked_by(
                    covers
                        .into_iter()
                        .flatten()
                        .map(|cover| ZoneId(first + u16::from(across + cover)))
                        .collect(),
                ),
            );
        }
    }
}

pub(super) enum Supply {
    /// Every card is in the pyramid, or the game adds its own piles.
    Nothing,
    /// `draw` cards at a time to one waste. In an open stock the top card can
    /// be paired too.
    Waste {
        draw: u8,
        redeals: Redeals,
        open: bool,
    },
    /// One card to each of `count` wastes at a time.
    Wastes { count: u8, redeals: u8 },
}

/// Remove matching cards from what `add` builds until none are left.
pub(super) fn pairing(
    identity: BuiltinIdentity,
    decks: u8,
    matching: PairMatch,
    supply: Supply,
    add: impl FnOnce(&mut Vec<ZoneSpec>),
) -> GameSpec {
    use ZoneRole::{Discard, Pyramid, Stock, Waste};
    let wastes = match supply {
        Supply::Nothing => 0,
        Supply::Waste { .. } => 1,
        Supply::Wastes { count, .. } => count,
    };
    let open = matches!(supply, Supply::Waste { open: true, .. });
    let mut zones = Vec::new();
    if wastes > 0 {
        zones.push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    }
    zones.extend((0..wastes).map(|i| {
        let name = match wastes {
            1 => "waste".into(),
            _ => format!("waste{}", i + 1),
        };
        ZoneSpec::new(name, Waste, Layout::Pile, (i + 1, 0))
    }));
    zones.push(ZoneSpec::new("removed", Discard, Layout::Pile, (4, 0)));
    add(&mut zones);
    let mut deal = vec![DealStep::OneEach {
        role: Pyramid,
        face_up: true,
    }];
    let mut from = vec![Pyramid];
    if wastes > 0 {
        deal.push(DealStep::Rest {
            role: Stock,
            face_up: open,
        });
        from.push(Waste);
    }
    if open {
        from.push(Stock);
    }
    GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks,
        run_suits: None,
        zones,
        deal,
        rules: vec![],
        stock: match supply {
            Supply::Waste { draw, redeals, .. } => Some(StockPolicy { draw, redeals }),
            _ => None,
        },
        deal_row: match supply {
            Supply::Wastes { redeals, .. } => Some(DealRowRule {
                to: Waste,
                require_no_empty: false,
                width: DealRowWidth::AllowFinalPartial,
                per_pile: 1,
                redeals,
            }),
            _ => None,
        },
        collect: None,
        pair: Some(PairRule {
            matching,
            reach: PairReach::Any,
            single: if matching == PairMatch::Sum(13) {
                SingleRemoval::Rank(Rank::King)
            } else {
                SingleRemoval::Never
            },
            from,
            to: Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(Discard),
    }
}

pub(super) fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in pairing rules are valid");
    Arc::new(spec)
}
