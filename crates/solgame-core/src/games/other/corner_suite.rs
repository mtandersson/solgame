use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    ColourRule, DealStep, EmptyAccepts, GameId, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep,
    Redeals, StockPolicy, SuitRule, WinRule, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("corner-suite", "Corner Suite", None);
pub const CORNER_SUITE: &str = IDENTITY.key;

pub fn corner_suite() -> Arc<GameSpec> {
    let mut zones = vec![
        ZoneSpec::new("stock", ZoneRole::Stock, Layout::Pile, (0, 0)),
        ZoneSpec::new("waste", ZoneRole::Waste, Layout::Pile, (1, 0)),
    ];
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile + 2, 0),
        )
        .capacity(13)
    }));
    zones.extend((0..9).map(|column| {
        ZoneSpec::new(
            format!("tableau{}", column + 1),
            ZoneRole::Tableau,
            Layout::FanDown,
            (column, 1),
        )
    }));
    let down = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let up_suited = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let rules = [
        (ZoneRole::Tableau, EmptyAccepts::None),
        (ZoneRole::Waste, EmptyAccepts::Any),
    ]
    .into_iter()
    .flat_map(|(from, empty)| {
        [
            MoveRule {
                from,
                to: ZoneRole::Tableau,
                max_run: MaxRun::One,
                run: down,
                onto: down,
                empty,
            },
            MoveRule {
                from,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run: up_suited,
                onto: up_suited,
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ]
    })
    .collect();
    let spec = GameSpec {
        id: GameId::new(IDENTITY.key),
        title: IDENTITY.title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        }],
        rules,
        stock: Some(StockPolicy {
            draw: 1,
            redeals: Redeals::Limited(0),
        }),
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
    spec.validate()
        .expect("built-in Corner Suite rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, corner_suite, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::NineNumbered),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Build nine columns from an entirely undealt deck.",
        layout: "Nine columns and four foundations start empty. All 52 cards begin face down in the stock.",
        stock: "Draw one to the waste each turn. The waste cannot be recycled.",
        tip: "A gap gives the waste a new home, but you cannot move a tableau card into it.",
        objective: "Build four foundations in suit from Ace through King.",
        moves: &[
            "Play one top card at a time. On a column, play exactly one rank lower, in any suit or colour.",
            "Only the top waste card can occupy a vacant column.",
            "Start a foundation with an Ace and follow it with the next rank in the same suit.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["empty tableau", "single cards", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
