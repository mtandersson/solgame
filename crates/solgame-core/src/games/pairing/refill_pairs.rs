//! Pairing slots that are refilled at once.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    DealStep, GameSpec, Layout, PairMatch, PairReach, PairRule, RefillRule, SingleRemoval, WinRule,
    ZoneRole, ZoneSpec,
};

/// The game is won when `to_remove` of the 52 cards are gone.
pub(super) fn refill_pairs(
    identity: BuiltinIdentity,
    slots: u8,
    grid: impl Fn(u8) -> (u8, u8),
    matching: PairMatch,
    single: SingleRemoval,
    to_remove: u16,
) -> Arc<GameSpec> {
    let mut zones = (0..slots)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::Pile,
                grid(column),
            )
            .capacity(1)
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "reserve",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (1, 0),
    ));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: Vec::new(),
        pair: Some(PairRule {
            matching,
            reach: PairReach::Any,
            single,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        refill: Some(RefillRule {
            count: 1,
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        win: match to_remove {
            52 => WinRule::AllCardsIn(ZoneRole::Discard),
            count => WinRule::CountIn {
                role: ZoneRole::Discard,
                count,
            },
        },
        ..GameSpec::named(identity)
    };
    spec.finish()
}
