use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealRowRule, DealRowWidth, DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule,
    SingleRemoval, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("five-piles", "Five Piles", None);
pub const FIVE_PILES: &str = IDENTITY.key;

pub fn five_piles() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("discard", ZoneRole::Discard, Layout::Pile, (1, 0)),
        ZoneSpec::new("grace1", ZoneRole::Reserve, Layout::Pile, (3, 0)).capacity(1),
        ZoneSpec::new("grace2", ZoneRole::Reserve, Layout::Pile, (4, 0)).capacity(1),
    ];
    zones.extend((0..5).map(|column| {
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
            DealStep::OneEach {
                role: ZoneRole::Tableau,
                face_up: true,
            },
            DealStep::Rest {
                role: ZoneRole::Stock,
                face_up: false,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: Some(DealRowRule {
            per_pile: 1,
            redeals: 0,
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::DivertFinalPartial {
                to: ZoneRole::Reserve,
            },
        }),
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![ZoneRole::Tableau, ZoneRole::Reserve],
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
    spec.validate()
        .expect("built-in Five Piles rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, five_piles, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::FiveAcross),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Discard matching pairs from five columns, with two reserve cards at the end.",
        layout: "Each column starts with one open card. Two reserve spaces are set aside for the last cards.",
        stock: "Deal a five-card row whenever you like, including onto vacant columns. The final two cards go to the two reserve spaces. There is no redeal.",
        tip: "When two pairings are possible, prefer the one that uncovers a card in a deeper column.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["baroness", "sum 13", "grace cards", "stock rows"],
    navigation: Navigation::Piles,
});
