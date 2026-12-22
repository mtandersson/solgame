use std::sync::Arc;

use super::builders::{keep_six_columns, single_pass, validated};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS, KINGS,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aunt-mary", "Aunt Mary", None);
pub const AUNT_MARY: &str = IDENTITY.key;

pub fn aunt_mary() -> Arc<GameSpec> {
    let mut spec = single_pass(IDENTITY.key, IDENTITY.title);
    keep_six_columns(&mut spec);
    spec.deal[0] = DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: (1..=6).rev().map(|open| (6, open)).collect(),
    };
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aunt_mary, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SixSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Read an uneven pattern of exposed cards across six equally deep columns.",
        layout: "Each of six columns holds six cards. From left to right, the exposed counts are six, five, four, three, two and one. The stock holds 16 cards.",
        stock: "Draw one card to the waste at a time. Only the top waste card is playable, and there is no recycle.",
        tip: "Play from the open columns when it helps uncover the deeper hidden cards on the right.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            KINGS,
            "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "six columns", "single pass"],
    navigation: Navigation::Piles,
});
