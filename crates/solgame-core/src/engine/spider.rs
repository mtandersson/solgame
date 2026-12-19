//! Spider suit profiles as data. One and two suits match the legacy [`crate::spider`] engine.
//! Finished runs go to the eight foundation zones, which accept no manual moves.

use std::sync::Arc;

use super::spec::*;
use crate::Suit;

pub const SPIDER_1SUIT: &str = "spider-1suit";
pub const SPIDER_2SUIT: &str = "spider-2suit";

pub const SPIDER_4SUIT: &str = "spider-4suit";
pub const SPIDER_4SUIT_SHUFFLE_REVISION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiderProfile {
    OneSuit,
    TwoSuit,
    FourSuit,
}

/// Compatibility factory for the two original generic profiles.
pub fn spider(two_suit: bool) -> Arc<GameSpec> {
    spider_with_profile(if two_suit {
        SpiderProfile::TwoSuit
    } else {
        SpiderProfile::OneSuit
    })
}

pub fn spider_with_profile(profile: SpiderProfile) -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    )];
    for i in 0..8u8 {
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
    for i in 0..10u8 {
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
    let (id, title, run_suits) = match profile {
        SpiderProfile::OneSuit => (
            SPIDER_1SUIT,
            "Spider (one suit)",
            Some(vec![Suit::Spades; 8]),
        ),
        SpiderProfile::TwoSuit => (
            SPIDER_2SUIT,
            "Spider (two suits)",
            Some([[Suit::Hearts; 4], [Suit::Spades; 4]].concat()),
        ),
        // The default two-deck order contains one of every rank/suit per deck.
        SpiderProfile::FourSuit => (SPIDER_4SUIT, "Spider (four suits)", None),
    };
    let spec = GameSpec {
        id: GameId::new(id),
        title: title.into(),
        rules_revision: 1,
        shuffle_revision: match profile {
            SpiderProfile::FourSuit => SPIDER_4SUIT_SHUFFLE_REVISION,
            _ => 1,
        },
        decks: 2,
        run_suits,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: [vec![6; 4], vec![5; 6]].concat(),
                face_up_tail: 1,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![MoveRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Tableau,
            max_run: MaxRun::Unlimited,
            run: same_suit_down,
            onto: any_suit_down,
            empty: EmptyAccepts::Any,
        }],
        stock: None,
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: true,
            width: DealRowWidth::Full,
        }),
        collect: Some(CollectRule {
            from: ZoneRole::Tableau,
            to: ZoneRole::Foundation,
            len: 13,
            link: same_suit_down,
        }),
        pair: None,
        flip_exposed: true,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
