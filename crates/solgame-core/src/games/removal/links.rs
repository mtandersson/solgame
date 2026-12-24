use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, Redeals, SingleRemoval,
    StockPolicy, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("links", "Links", None);
pub const LINKS: &str = IDENTITY.key;

pub fn links() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (2, 0)),
    ];
    zones.extend((0..7).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));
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
                heights: vec![4, 5, 5, 5, 5, 5, 4],
                face_up_tail: 5,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: Vec::new(),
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
            from: vec![ZoneRole::Tableau, ZoneRole::Waste],
            to: ZoneRole::Discard,
        }),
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
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in Links rules are valid");
    Arc::new(spec)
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
