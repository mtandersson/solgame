//! Single-card grids with automatic supply.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    DealStep, GameSpec, GroupRule, Layout, PairMatch, PairReach, PairRule, RefillRule,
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
    spec.finish()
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
    zones.push(ZoneSpec::stock((0, 0)));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 1),
    ));
    GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![],
        pair: Some(PairRule {
            matching,
            reach,
            single,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        win: WinRule::AllCardsIn(ZoneRole::Discard),
        ..GameSpec::named(identity)
    }
}
