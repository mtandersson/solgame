use std::sync::Arc;

use super::top_pairs::{top_pairs, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::GameSpec;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("patient-pairs", "Patient Pairs", None);
pub const PATIENT_PAIRS: &str = IDENTITY.key;

pub fn patient_pairs() -> Arc<GameSpec> {
    top_pairs(IDENTITY, &[4; 13], 4, Supply::None)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    patient_pairs,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::PairingColumns {
                columns: 13,
                refill: false,
            }),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Pyramid,
        rules: RuleText {
            summary: "Clear the table by removing equal ranks in pairs.",
            layout:
                "Thirteen columns start with four face-up cards each. There are no reserve cards.",
            stock: "Cards cannot be drawn or redealt by hand.",
            tip: "Pair cards to reveal the ranks buried deepest in the columns.",
            objective: "Remove all 52 cards in matching pairs.",
            moves: &[
                "Pair equal ranks from two exposed column ends. Vacant columns stay empty.",
                "Suits do not matter when two exposed ranks match.",
            ],
        },
        difficulty: Difficulty::Moderate,
        tags: &["equal-rank pairs", "no manual draws"],
        navigation: Navigation::Piles,
    },
);
