use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    DealStep, GameSpec, Layout, PairMatch, PairReach, PairRule, SingleRemoval, WinRule, ZoneRole,
    ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fourteen-out", "Fourteen Out", None);
pub const FOURTEEN_OUT: &str = IDENTITY.key;

pub fn fourteen_out() -> Arc<GameSpec> {
    let mut zones = ZoneSpec::columns(12).collect::<Vec<_>>();
    zones.push(ZoneSpec::new(
        "discard",
        ZoneRole::Discard,
        Layout::Pile,
        (0, 0),
    ));

    let spec = GameSpec {
        zones,
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![5, 5, 5, 5, 4, 4, 4, 4, 4, 4, 4, 4],
            face_up_tail: 5,
        }],
        rules: Vec::new(),
        pair: Some(PairRule {
            matching: PairMatch::Sum(14),
            reach: PairReach::Any,
            single: SingleRemoval::Never,
            from: vec![ZoneRole::Tableau],
            to: ZoneRole::Discard,
        }),
        win: WinRule::AllCardsIn(ZoneRole::Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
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
        tip: "Either pair two Sevens or use complementary ranks, such as Ace and King. Suits are irrelevant.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["pairs", "sum 14", "no stock", "all visible"],
    navigation: Navigation::Piles,
}).also_called(&["Fourteen Off", "Fourteen Puzzle", "Take Fourteen"]);
