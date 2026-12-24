use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameSpec, Layout, PairMatch, PairReach, PairRule, SingleRemoval, WinRule, ZoneRole,
    ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nestor", "Nestor", None);
pub const NESTOR: &str = IDENTITY.key;

pub fn nestor() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(8).collect::<Vec<_>>();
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
        pair: Some(PairRule {
            matching: PairMatch::EqualRank,
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau, ZoneRole::Reserve],
            to: ZoneRole::Discard,
        }),
        win: WinRule::AllCardsIn(ZoneRole::Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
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
        tip: "Removing a pair of column tops exposes two cards. Reserve cards can be useful when the columns stop offering matches.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["equal ranks", "open tableau", "reserves", "no stock"],
    navigation: Navigation::Piles,
});
