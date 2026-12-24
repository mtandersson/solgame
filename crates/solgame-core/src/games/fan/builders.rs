//! Shared recipes for these game declarations.

use std::sync::Arc;

use super::classic::fan;
use crate::engine::registry::BuiltinIdentity;
use crate::engine::*;
use crate::{Rank, Suit};

pub(super) struct FanRules {
    pub(super) rank: RankStep,
    pub(super) suit: SuitRule,
    pub(super) empty: EmptyAccepts,
    pub(super) capacity: Option<u8>,
    pub(super) opening_bottom: Option<Rank>,
    pub(super) redeal: Option<DealStep>,
    pub(super) opening: FanOpening,
    pub(super) homes: FanHomes,
}

#[derive(Clone, Copy)]
pub(super) enum FanOpening {
    FullDeck,
    AcesHome,
    DealtHomeBase,
}

#[derive(Clone, Copy)]
pub(super) enum FanHomes {
    Suited,
    Alternating,
    SuitedWrapping,
}

pub(super) fn classic_reshuffle_fan(
    identity: BuiltinIdentity,
    suit: SuitRule,
    one_buried_draw: bool,
) -> Arc<GameSpec> {
    build_fan(
        identity,
        FanRules {
            rank: RankStep::Descending,
            suit,
            empty: EmptyAccepts::None,
            capacity: None,
            opening_bottom: None,
            redeal: Some(DealStep::ShuffledFans {
                batch: 3,
                redeals: 2,
                one_buried_draw,
            }),
            opening: FanOpening::FullDeck,
            homes: FanHomes::Suited,
        },
    )
}

pub(super) fn build_fan(identity: BuiltinIdentity, profile: FanRules) -> Arc<GameSpec> {
    let row = match profile.redeal {
        Some(DealStep::OrderedFans { .. }) => 6,
        Some(_) if matches!(profile.opening, FanOpening::AcesHome) => 8,
        Some(_) => 9,
        None => 9,
    };
    let mut zones = (0..row * 2)
        .map(|column| {
            let zone = ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column % row, column / row),
            );
            let zone = if matches!(profile.opening, FanOpening::DealtHomeBase) && column >= 15 {
                zone.empty_override(EmptyAccepts::Any)
            } else {
                zone
            };
            match profile.capacity {
                Some(capacity) => zone.capacity(capacity),
                None => zone,
            }
        })
        .collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        let zone = ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13);
        if matches!(profile.homes, FanHomes::Alternating) {
            zone
        } else {
            zone.fixed_suit(suit)
        }
    }));
    let link = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let (home_link, home_open) = match profile.homes {
        FanHomes::Suited => (
            Link {
                rank: RankStep::Ascending,
                suit: SuitRule::Same,
                ..link
            },
            EmptyAccepts::Rank(Rank::Ace),
        ),
        FanHomes::Alternating => (
            Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                ..link
            },
            EmptyAccepts::Rank(Rank::Ace),
        ),
        FanHomes::SuitedWrapping => (
            Link {
                rank: RankStep::AscendingWrap,
                suit: SuitRule::Same,
                ..link
            },
            EmptyAccepts::SharedFoundationBase,
        ),
    };
    let rules = vec![
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: if matches!(profile.opening, FanOpening::DealtHomeBase) {
                MaxRun::OneWithZoneBuffers
            } else {
                MaxRun::One
            },
            run: link,
            onto: Link {
                rank: profile.rank,
                suit: profile.suit,
                ..link
            },
            empty: profile.empty,
        },
        MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            max_run: MaxRun::One,
            run: link,
            onto: home_link,
            empty: home_open,
        },
    ];
    let mut deal = if let Some(redeal) = profile.redeal {
        zones.push(ZoneSpec::new(
            "redeal",
            ZoneRole::Stock,
            Layout::Pile,
            (0, 0),
        ));
        let mut steps = Vec::new();
        if matches!(profile.opening, FanOpening::AcesHome) {
            steps.push(DealStep::RankToSuitPiles {
                role: ZoneRole::Foundation,
                rank: Rank::Ace,
            });
        }
        steps.push(redeal);
        steps
    } else if matches!(profile.opening, FanOpening::DealtHomeBase) {
        vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: [vec![3; 15], vec![2; 3]].concat(),
                face_up_tail: 3,
            },
            DealStep::LastCardToSuitPile {
                role: ZoneRole::Foundation,
            },
        ]
    } else {
        vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: [vec![3; 17], vec![1]].concat(),
            face_up_tail: 3,
        }]
    };
    if let Some(rank) = profile.opening_bottom {
        deal.push(DealStep::StableRankFirst {
            role: ZoneRole::Tableau,
            rank,
        });
    }
    let spec = GameSpec {
        id: GameId::new(identity.key),
        title: identity.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal,
        rules,
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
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
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in fan game rules are valid");
    Arc::new(spec)
}

pub(super) fn playable_fan(identity: BuiltinIdentity, cells: bool) -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut game = fan();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(identity.key);
    spec.title = identity.title.into();
    let route = spec
        .rules
        .iter_mut()
        .find(|r| r.from == Tableau && r.to == Tableau)
        .expect("fan tableau rule");
    route.onto = Link {
        rank: RankStep::Descending,
        colour: if cells {
            ColourRule::Any
        } else {
            ColourRule::Alternating
        },
        suit: if cells { SuitRule::Same } else { SuitRule::Any },
    };
    route.run = route.onto;
    if cells {
        route.max_run = MaxRun::FreeCellsOnly;
    }
    let takeback = MoveRule {
        from: Foundation,
        max_run: MaxRun::One,
        ..*route
    };
    spec.rules.push(takeback);
    spec.validate()
        .expect("valid fan tableau and takeback rules");
    game
}
