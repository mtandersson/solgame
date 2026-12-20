//! Spider suit profiles as data. One and two suits match the legacy [`crate::spider`] engine.
//! Spiderette shares its movement and automatic run collection.

use std::sync::Arc;

use super::spec::*;
use crate::Suit;

pub const SPIDER_1SUIT: &str = "spider-1suit";
pub const SPIDER_2SUIT: &str = "spider-2suit";

pub const SPIDER_4SUIT: &str = "spider-4suit";
pub const SPIDER_4SUIT_SHUFFLE_REVISION: u8 = 1;
pub const SPIDERETTE: &str = "spiderette";
pub const SPIDERETTE_SHUFFLE_REVISION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiderProfile {
    OneSuit,
    TwoSuit,
    FourSuit,
    Spiderette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpideretteSuits {
    One,
    Two,
    Four,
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
        SpiderProfile::FourSuit => (SPIDER_4SUIT, "Spider (four suits)", None),
        SpiderProfile::Spiderette => return spiderette(SpideretteSuits::Four),
    };
    let revision = if profile == SpiderProfile::FourSuit {
        SPIDER_4SUIT_SHUFFLE_REVISION
    } else {
        1
    };
    build(
        id,
        title,
        run_suits,
        false,
        revision,
        matches!(profile, SpiderProfile::TwoSuit | SpiderProfile::FourSuit),
    )
}

pub fn spiderette(suits: SpideretteSuits) -> Arc<GameSpec> {
    let (id, title, run_suits) = match suits {
        SpideretteSuits::One => (
            "spiderette-1suit",
            "Spiderette (one suit)",
            Some(vec![Suit::Spades; 4]),
        ),
        SpideretteSuits::Two => (
            "spiderette-2suit",
            "Spiderette (two suits)",
            Some(vec![Suit::Hearts, Suit::Hearts, Suit::Spades, Suit::Spades]),
        ),
        SpideretteSuits::Four => (SPIDERETTE, "Spiderette", None),
    };
    build(
        id,
        title,
        run_suits,
        true,
        SPIDERETTE_SHUFFLE_REVISION,
        suits == SpideretteSuits::Four,
    )
}

fn build(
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
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}
