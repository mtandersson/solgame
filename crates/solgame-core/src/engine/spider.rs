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

pub const BLACK_WIDOW: &str = "black-widow";
pub const TARANTULA: &str = "tarantula";
pub const RELAXED_SPIDER: &str = "relaxed-spider";
pub const WILL_O_THE_WISP: &str = "will-o-the-wisp";
pub const GROUNDS_FOR_A_DIVORCE: &str = "grounds-for-a-divorce";

pub fn black_widow() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, BLACK_WIDOW, "Black Widow");
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::Unlimited;
    transfer.run.suit = SuitRule::Any;
    finish_variant(spec)
}

pub fn tarantula() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, TARANTULA, "Tarantula");
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::Unlimited;
    transfer.run.colour = ColourRule::Same;
    transfer.run.suit = SuitRule::Any;
    finish_variant(spec)
}

pub fn relaxed_spider() -> Arc<GameSpec> {
    let mut spec = variant(SpiderProfile::FourSuit, RELAXED_SPIDER, "Relaxed Spider");
    spec.rules[0].max_run = MaxRun::Unlimited;
    spec.deal_row
        .as_mut()
        .expect("Spider stock rows")
        .require_no_empty = false;
    finish_variant(spec)
}

pub fn will_o_the_wisp() -> Arc<GameSpec> {
    let mut spec = variant(
        SpiderProfile::Spiderette,
        WILL_O_THE_WISP,
        "Will o’ the Wisp",
    );
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![3; 7],
        face_up_tail: 1,
    };
    spec.rules[0].max_run = MaxRun::Unlimited;
    finish_variant(spec)
}

pub fn grounds_for_a_divorce() -> Arc<GameSpec> {
    let mut spec = variant(
        SpiderProfile::FourSuit,
        GROUNDS_FOR_A_DIVORCE,
        "Grounds for a Divorce",
    );
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![5; 10],
        face_up_tail: 5,
    };
    let transfer = &mut spec.rules[0];
    transfer.max_run = MaxRun::Unlimited;
    transfer.run.rank = RankStep::DescendingWrap;
    transfer.onto.rank = RankStep::DescendingWrap;
    spec.collect
        .as_mut()
        .expect("Spider collects runs")
        .link
        .rank = RankStep::DescendingWrap;
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::OccupiedOnly,
    });
    finish_variant(spec)
}

fn variant(profile: SpiderProfile, id: &str, title: &str) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(spider_with_profile(profile));
    spec.id = GameId::new(id);
    spec.title = title.into();
    spec
}

fn finish_variant(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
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

#[cfg(test)]
mod variant_tests {
    use super::*;
    use crate::engine::{registry, save::SaveGame, Action, Game as _};

    #[test]
    fn spider_variants_preserve_their_seeded_openings_and_save_ids() {
        for (id, heights, open, stock_count, homes) in [
            (BLACK_WIDOW, [vec![6; 4], vec![5; 6]].concat(), 1, 50, 8),
            (TARANTULA, [vec![6; 4], vec![5; 6]].concat(), 1, 50, 8),
            (RELAXED_SPIDER, [vec![6; 4], vec![5; 6]].concat(), 1, 50, 8),
            (WILL_O_THE_WISP, vec![3; 7], 1, 31, 4),
            (GROUNDS_FOR_A_DIVORCE, vec![5; 10], 5, 54, 8),
        ] {
            let entry = registry::lookup_str(id).unwrap();
            let mut game = entry.start(17).unwrap();
            let spec = game.spec();
            let stock = spec.first_of(ZoneRole::Stock).unwrap();
            let columns = spec.zones_of(ZoneRole::Tableau);
            assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), homes, "{id}");
            assert_eq!(game.zone(stock).len(), stock_count, "{id}");
            assert_eq!(columns.len(), heights.len(), "{id}");
            for (col, height) in columns.into_iter().zip(heights) {
                let pile = game.zone(col);
                assert_eq!(pile.len(), height, "{id}");
                for (i, card) in pile.iter().enumerate() {
                    assert_eq!(card.face_up, i >= height - open, "{id}");
                }
            }

            let mut save = SaveGame::new(game.deal_id());
            assert_eq!(game.spec().id.as_str(), id);
            game.apply(Action::DealRow).unwrap();
            save.actions.push(Action::DealRow);
            let restored = SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap();
            assert_eq!(restored.deal_id(), game.deal_id(), "{id}");
            assert_eq!(restored.view(), game.view(), "{id}");
        }
    }

    #[test]
    fn wisp_final_row_reaches_only_the_first_three_columns() {
        let mut game = registry::lookup_str(WILL_O_THE_WISP)
            .unwrap()
            .start(17)
            .unwrap();
        let columns = game.spec().zones_of(ZoneRole::Tableau);
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        for remaining in [24, 17, 10, 3] {
            game.apply(Action::DealRow).unwrap();
            assert_eq!(game.zone(stock).len(), remaining);
        }
        let heights: Vec<_> = columns.iter().map(|&col| game.zone(col).len()).collect();
        game.apply(Action::DealRow).unwrap();
        assert!(game.zone(stock).is_empty());
        for (i, &col) in columns.iter().enumerate() {
            assert_eq!(game.zone(col).len(), heights[i] + usize::from(i < 3));
        }
    }
}
