use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("australian-patience", "Australian Patience", None);
pub const AUSTRALIAN_PATIENCE: &str = IDENTITY.key;

pub fn australian_patience() -> Arc<GameSpec> {
    let mut zones = (0..7)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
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

    let arbitrary_packet = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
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
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4; 7],
                face_up_tail: 4,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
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
        stock: "Draw one card onto the waste at a time. Only its top card is playable, and the stock is not recycled.",
        tip: "Keep an empty column for a King, and think twice before burying a useful waste card.",
        objective: FOUNDATIONS,
        moves: &[
            "Move a face-up tableau card together with every card covering it. The packet does not need to be ordered or in one suit.",
            "The first card in the packet must be one rank below the destination card and match its suit.",
            "Only a King or a packet led by a King can fill an empty column.",
            "Move a single top card from the tableau or waste to a matching foundation. Cards do not return from foundations.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["foundations", "unordered groups", "same suit", "one pass"],
    navigation: Navigation::Piles,
});
