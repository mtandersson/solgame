//! Non-wrapping Golf profiles.

use std::sync::Arc;

use crate::engine::registry::BuiltinIdentity;
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::golf::COLUMNS;

pub(super) fn golf_profile(identity: BuiltinIdentity, tableau_deal: DealStep) -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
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
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            tableau_deal,
            DealStep::OneEach {
                role: ZoneRole::Waste,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Waste,
            max_run: MaxRun::One,
            run: Link {
                rank: RankStep::Any,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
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
        deal_row: None,
        collect: None,
        pair: None,
        flip_exposed: false,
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
        win: WinRule::ZonesEmpty(ZoneRole::Tableau),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
