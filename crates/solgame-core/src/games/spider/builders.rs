//! Shared Spider deal, move and run-collection recipes.

use std::sync::Arc;

use super::spider_with_profile;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::spider::SpiderProfile;
use crate::engine::*;
use crate::Suit;

pub(super) fn variant(profile: SpiderProfile, identity: BuiltinIdentity) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(spider_with_profile(profile));
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    spec
}

pub(super) fn finish_variant(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(super) fn build(
    id: &str,
    title: &str,
    run_suits: Option<Vec<Suit>>,
    small: bool,
    shuffle_revision: u8,
    empty_buffers: bool,
) -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    )];
    for i in 0..if small { 4u8 } else { 8u8 } {
        zones.push(
            ZoneSpec::new(
                format!("foundation{}", i + 1),
                ZoneRole::Foundation,
                Layout::Pile,
                (2 + i, 0),
            )
            .capacity(13),
        );
    }
    for i in 0..if small { 7u8 } else { 10u8 } {
        zones.push(ZoneSpec::new(
            format!("tableau{}", i + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (i, 1),
        ));
    }
    let same_suit_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let any_suit_down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(id),
        title: title.into(),
        rules_revision: 1,
        shuffle_revision,
        decks: if small { 1 } else { 2 },
        run_suits,
        zones,
        deal: vec![
            if small {
                DealStep::Staircase(ZoneRole::Tableau)
            } else {
                DealStep::Heights {
                    role: ZoneRole::Tableau,
                    heights: [vec![6; 4], vec![5; 6]].concat(),
                    face_up_tail: 1,
                }
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: if empty_buffers {
                MaxRun::UnlimitedWithEmptyBuffers
            } else {
                MaxRun::Unlimited
            },
            run: same_suit_down,
            onto: any_suit_down,
            empty: EmptyAccepts::Any,
        }],
        stock: None,
        deal_row: Some(DealRowRule {
            per_pile: 1,
            redeals: 0,
            to: ZoneRole::Tableau,
            require_no_empty: true,
            width: if small {
                DealRowWidth::AllowFinalPartial
            } else {
                DealRowWidth::Full
            },
        }),
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: same_suit_down,
        }),
        pair: None,
        flip_exposed: true,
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
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
