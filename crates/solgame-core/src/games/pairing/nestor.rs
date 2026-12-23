use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, SingleRemoval, WinRule,
    ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nestor", "Nestor", None);
pub const NESTOR: &str = IDENTITY.key;

pub fn nestor() -> Arc<GameSpec> {
    let mut zones = (0..8)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("reserve{}", i + 1),
            ZoneRole::Reserve,
            Layout::Pile,
            (i, 0),
        )
        .capacity(1)
    }));
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    ));
    let spec = GameSpec {
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![
            DealStep::RankDistinctEightBySix {
                role: ZoneRole::Tableau,
            },
            DealStep::OneEach {
                role: ZoneRole::Reserve,
                face_up: true,
            },
        ],
        rules: vec![],
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::EqualRank,
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau, ZoneRole::Reserve],
            to: ZoneRole::Discard,
        }),
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        gather: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Discard),
    };
    spec.validate().expect("built-in Nestor rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, nestor, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::ReserveStrip),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Find equal ranks among eight columns and four independent reserve cards.",
        layout: "Each column has six open cards with no repeated rank. Four other cards start individually available in the reserve.",
        stock: "The whole deck is already dealt. No spaces refill and there is no stock.",
        tip: "Removing a pair of column tops exposes two cards. Reserve cards can be useful when the columns stop offering matches.",
        objective: "Discard all 52 cards as equal-rank pairs.",
        moves: &[
            "Use a column's exposed top or any remaining reserve card.",
            "Match two cards of the same rank, regardless of suit and position.",
            "No single card may be removed, and cards never move to vacant columns or reserve spaces.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "open tableau", "reserves", "no stock"],
    navigation: Navigation::Piles,
});
