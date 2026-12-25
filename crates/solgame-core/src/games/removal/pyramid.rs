use super::builders::add_pyramid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pyramid-single-pass", "Pyramid", None);
pub const PYRAMID: &str = IDENTITY.key;

pub fn pyramid() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", Waste, Layout::Pile, (2, 0)),
        ZoneSpec::new("removed", Discard, Layout::Pile, (4, 0)),
    ];
    add_pyramid(&mut zones);
    let spec = GameSpec {
        zones,
        deal: vec![DealStep::one_each(Pyramid), DealStep::REST],
        rules: vec![],
        stock: Some(StockPolicy::new(1, Redeals::Limited(0))),
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![Pyramid, Waste],
            to: Discard,
        }),
        win: WinRule::ZonesEmpty(Pyramid),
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
}).exposed_cards();
