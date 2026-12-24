//! Non-wrapping Golf profiles.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::golf::COLUMNS;

pub(super) fn golf_profile(identity: BuiltinIdentity, tableau_deal: DealStep) -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (2, 0)),
    ];
    for column in 0..COLUMNS {
        zones.push(ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column as u8, 1),
        ));
    }
    let spec = GameSpec {
        zones,
        deal: vec![
            tableau_deal,
            DealStep::OneEach {
                role: ZoneRole::Waste,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Waste,
            max_run: MaxRun::One,
            run: Link::ANY,
            onto: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            empty: EmptyAccepts::None,
        }],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        win: WinRule::ZonesEmpty(ZoneRole::Tableau),
        ..GameSpec::named(identity)
    };
    spec.finish()
}
