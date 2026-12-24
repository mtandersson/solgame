use std::sync::Arc;

use super::builders::add_pyramid;
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{
    DealStep, GameSpec, Layout, PairMatch, PairReach, PairRule, Redeals, SingleRemoval,
    StockPolicy, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pyramid-single-pass", "Pyramid", None);
pub const PYRAMID: &str = IDENTITY.key;

pub fn pyramid() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (2, 0)),
        ZoneSpec::new("removed", ZoneRole::Discard, Layout::Pile, (4, 0)),
    ];
    add_pyramid(&mut zones);
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::OneEach {
                role: ZoneRole::Pyramid,
                face_up: true,
            },
            DealStep::REST,
        ],
        rules: vec![],
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Pyramid, ZoneRole::Waste],
            to: ZoneRole::Discard,
        }),
        win: WinRule::ZonesEmpty(ZoneRole::Pyramid),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pyramid, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pair exposed cards to make 13. Remove kings alone.",
        layout: "Twenty-eight cards are arranged in seven overlapping rows. A card is exposed when no remaining card covers it. The rest form the stock.",
        tip: "Prefer pairs that uncover another card, especially when both cards are in the pyramid.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["pairing", "single pass", "sum 13"],
    navigation: Navigation::ExposedCards,
});
