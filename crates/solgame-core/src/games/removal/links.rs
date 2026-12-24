use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, GameSpec, Layout, PairMatch, PairReach, PairRule, Redeals, SingleRemoval,
    StockPolicy, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("links", "Links", None);
pub const LINKS: &str = IDENTITY.key;

pub fn links() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::stock((0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (2, 0)),
    ];
    zones.extend(ZoneSpec::columns(7));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4, 5, 5, 5, 5, 5, 4],
                face_up_tail: 5,
            },
            DealStep::REST,
        ],
        rules: Vec::new(),
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Tableau, ZoneRole::Waste],
            to: ZoneRole::Discard,
        }),
        win: WinRule::AllCardsIn(ZoneRole::Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, links, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenDiscard),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Pair the top cards of piles to make 13. Kings go alone.",
        layout: "Seven open columns hold 33 cards, with one fewer card in each outside column. The other 19 cards become the stock.",
        tip: "Pair the top of the waste with a column when you can; uncovering the previous waste card can give you another match.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["pairs", "sum 13", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
