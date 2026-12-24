//! Single-card grids with automatic supply.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    DealStep, GameId, GameSpec, GroupRule, Layout, PairMatch, PairReach, PairRule, RefillRule,
    SingleRemoval, WinRule, ZoneRole, ZoneSpec,
};

pub(super) fn group_grid(
    identity: BuiltinIdentity,
    slots: u8,
    width: u8,
    rule: GroupRule,
    single: SingleRemoval,
) -> Arc<GameSpec> {
    let mut spec = grid(
        identity,
        slots,
        width,
        PairMatch::Group(rule),
        PairReach::Any,
        single,
    );
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Stock,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    checked(spec)
}

pub(super) fn grid(
    identity: BuiltinIdentity,
    slots: u8,
    width: u8,
    matching: PairMatch,
    reach: PairReach,
    single: SingleRemoval,
) -> GameSpec {
    let mut zones = (0..slots)
        .map(|i| {
            let (col, row) = (i % width, i / width);
            // Give the four-wide lattice an extra left column for its supply.
            let (grid, layout) = if matching == PairMatch::SameSuitNonAce
                || matches!(matching, PairMatch::Group(_))
            {
                ((col + 2, row), Layout::FanDown)
            } else {
                ((col, row), Layout::Pile)
            };
            ZoneSpec::new(format!("grid{}", i + 1), ZoneRole::Tableau, layout, grid).capacity(1)
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 1),
    ));
    GameSpec {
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
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching,
            reach,
            single,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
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
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    }
}

pub(super) fn checked(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate()
        .expect("valid automatic-supply pairing game");
    Arc::new(spec)
}
