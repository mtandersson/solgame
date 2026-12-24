use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep, Redeals,
    StockPolicy, SuitRule, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("australian-patience", "Australian Patience", None);
pub const AUSTRALIAN_PATIENCE: &str = IDENTITY.key;

pub fn australian_patience() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(7).collect::<Vec<_>>();
    zones.push(ZoneSpec::stock((0, 0)));
    zones.push(ZoneSpec::new(
        "waste",
        ZoneRole::Waste,
        Layout::Pile,
        (1, 0),
    ));
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(index, suit)| {
        ZoneSpec::new(
            format!("foundation{}", index + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (3 + index as u8, 0),
        )
        .fixed_suit(suit)
        .capacity(13)
    }));

    let arbitrary_packet = Link::ANY;
    let build_down = Link {
        rank: RankStep::Descending,
        suit: SuitRule::Same,
        ..arbitrary_packet
    };
    let build_up = Link {
        rank: RankStep::Ascending,
        ..build_down
    };
    let rules = [
        (ZoneRole::Tableau, MaxRun::Unlimited),
        (ZoneRole::Waste, MaxRun::One),
    ]
    .into_iter()
    .flat_map(|(from, max_run)| {
        [
            MoveRule {
                from,
                to: ZoneRole::Tableau,
                max_run,
                run: arbitrary_packet,
                onto: build_down,
                empty: EmptyAccepts::Rank(Rank::King),
            },
            MoveRule {
                from,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run: arbitrary_packet,
                onto: build_up,
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ]
    })
    .collect();
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4; 7],
                face_up_tail: 4,
            },
            DealStep::REST,
        ],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, australian_patience, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Move open packets even when the cards inside them are out of sequence.",
        layout: "Seven columns start with four open cards each. The 24 remaining cards form the stock; the waste and foundations start empty.",
        tip: "Keep an empty column for a King, and think twice before burying a useful waste card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "one pass"],
    navigation: Navigation::Piles,
});
