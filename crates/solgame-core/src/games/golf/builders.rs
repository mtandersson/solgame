//! Non-wrapping Golf profiles.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, Link, MoveRule, RankStep, Redeals, StockPolicy,
    WinRule, ZoneRole, ZoneSpec,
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
            DealStep::one_each(ZoneRole::Waste),
            DealStep::REST,
        ],
        rules: vec![MoveRule::single(
            ZoneRole::Tableau,
            ZoneRole::Waste,
            Link::ANY.step(RankStep::Adjacent),
            EmptyAccepts::None,
        )],
        stock: Some(StockPolicy::new(1, Redeals::Limited(0))),
        win: WinRule::ZonesEmpty(ZoneRole::Tableau),
        ..GameSpec::named(identity)
    };
    spec.finish()
}
