use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep, SuitRule, ZoneRole,
    ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bakers-dozen", "Baker's Dozen", None);
pub const BAKERS_DOZEN: &str = IDENTITY.key;

pub fn bakers_dozen() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(13).collect::<Vec<_>>();
    zones.extend(Suit::ALL.into_iter().enumerate().map(|(pile, suit)| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile as u8, 0),
        )
        .capacity(13)
        .fixed_suit(suit)
    }));

    let run = Link::ANY;
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::Heights {
                role: ZoneRole::Tableau,
                heights: vec![4; 13],
                face_up_tail: 4,
            },
            DealStep::StableRankFirst {
                role: ZoneRole::Tableau,
                rank: Rank::King,
            },
        ],
        rules: vec![
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Tableau,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Descending,
                    ..run
                },
                empty: EmptyAccepts::None,
            },
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Ascending,
                    suit: SuitRule::Same,
                    ..run
                },
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ],
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers_dozen, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::ThirteenHomes),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Build four suited foundations from thirteen columns with no spare cells.",
        layout: "Each column begins with four open cards. Kings sit at the bottom of their own column.",
        tip: "Look at the cards already visible under a column before covering its top card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["thirteen columns", "open tableau", "singles", "no stock"],
    navigation: Navigation::Piles,
});
