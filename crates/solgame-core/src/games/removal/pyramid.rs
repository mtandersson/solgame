use std::sync::Arc;

use super::builders::add_pyramid;
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, Redeals, SingleRemoval,
    StockPolicy, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pyramid-single-pass", "Pyramid", None);
pub const PYRAMID: &str = IDENTITY.key;

pub fn pyramid() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (2, 0)),
        ZoneSpec::new("removed", ZoneRole::Discard, Layout::Pile, (4, 0)),
    ];
    add_pyramid(&mut zones);
    let spec = GameSpec {
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Pyramid,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Pyramid, ZoneRole::Waste],
            to: ZoneRole::Discard,
        }),
        flip_exposed: false,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        win: WinRule::ZonesEmpty(ZoneRole::Pyramid),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pyramid, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pair exposed cards to make 13. Remove kings alone.",
        layout: "Twenty-eight cards are arranged in seven overlapping rows. A card is exposed when no remaining card covers it. The rest form the stock.",
        stock: "Turn one card onto the waste at a time. Only its top card can help a pairing. There is no redeal.",
        tip: "Prefer pairs that uncover another card, especially when both cards are in the pyramid.",
        objective: "Win by clearing all cards in the pyramid.",
        moves: &[
            "Pair exposed cards whose ranks add to 13: Ace is 1, Jack is 11, and Queen is 12.",
            "Remove an exposed King by itself.",
            "A top waste card can pair with an exposed pyramid card; buried cards cannot play.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["pairing", "single pass", "sum 13"],
    navigation: Navigation::ExposedCards,
});
