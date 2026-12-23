use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, GameId, GameSpec, Layout, PairMatch, PairReach, PairRule, SingleRemoval, WinRule,
    ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fourteen-out", "Fourteen Out", None);
pub const FOURTEEN_OUT: &str = IDENTITY.key;

pub fn fourteen_out() -> Arc<GameSpec> {
    let mut zones = (0..12)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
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
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![5, 5, 5, 5, 4, 4, 4, 4, 4, 4, 4, 4],
            face_up_tail: 5,
        }],
        rules: Vec::new(),
        stock: None,
        deal_row: None,
        collect: None,
        pair: Some(PairRule {
            matching: PairMatch::Sum(14),
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau],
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
    spec.validate()
        .expect("built-in Fourteen Out rules are valid");
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fourteen_out, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TwelveDiscard),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear an open deck by pairing cards whose ranks add to 14.",
        layout: "Twelve open piles hold the whole deck. The four leftmost piles each have one more card than the other eight.",
        stock: "There is no stock and no replacement after a match.",
        tip: "Either pair two Sevens or use complementary ranks, such as Ace and King. Suits are irrelevant.",
        objective: "Discard all 52 cards in 26 pairs.",
        moves: &[
            "Match only the top cards of two different piles.",
            "Count Ace as 1, Jack as 11, Queen as 12 and King as 13.",
            "No card can be discarded alone. Clearing a pile leaves it empty.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["pairs", "sum 14", "no stock", "all visible"],
    navigation: Navigation::Piles,
}).also_called(&["Fourteen Off", "Fourteen Puzzle", "Take Fourteen"]);
