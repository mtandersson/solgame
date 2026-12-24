//! Pairing slots that are refilled at once.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, RefillRule, SingleRemoval,
    WinRule, ZoneRole, ZoneSpec,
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
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching,
            reach: PairReach::Any,
            single,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: Some(RefillRule {
            count: 1,
            from: ZoneRole::Stock,
            to: ZoneRole::Tableau,
            fallback: None,
        }),
        reach: None,
        clock: None,
        gather: None,
        rotations: None,
        jokers: 0,
        left_out: Vec::new(),
        raise_buried: false,
        home_order: None,
        flip_exposed: false,
        win: match to_remove {
            52 => WinRule::AllCardsIn(ZoneRole::Discard),
            count => WinRule::CountIn {
                role: ZoneRole::Discard,
                count,
            },
        },
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
