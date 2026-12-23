use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::{Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bakers-dozen", "Baker's Dozen", None);
pub const BAKERS_DOZEN: &str = IDENTITY.key;

pub fn bakers_dozen() -> Arc<GameSpec> {
    let mut zones = (0..13)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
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

    let run = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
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
        stock: None,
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers_dozen, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::ThirteenHomes),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Build four suited foundations from thirteen columns with no spare cells.",
        layout: "Each column begins with four open cards. Kings sit at the bottom of their own column.",
        stock: "The whole deck is on the table from the start. There is no stock or redeal.",
        tip: "Look at the cards already visible under a column before covering its top card.",
        objective: "Move all 52 cards to their suited Ace-to-King foundations.",
        moves: &[
            "Only the exposed top card of a column can move.",
            "Build a column downward by one rank, regardless of suit. An empty column cannot be refilled.",
            "Place Aces on the foundations and build each up in suit through King.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["thirteen columns", "open tableau", "singles", "no stock"],
    navigation: Navigation::Piles,
});
