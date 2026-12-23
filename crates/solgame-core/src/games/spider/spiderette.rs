use std::sync::Arc;

use super::builders::build;
use super::spider_with_profile;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    FocusPolicy, Navigation, RuleText, Strip,
};
use crate::engine::spider::{SpiderProfile, SpideretteSuits, SPIDERETTE_SHUFFLE_REVISION};
use crate::engine::GameSpec;
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("spiderette", "Spiderette", None);
pub const SPIDERETTE: &str = IDENTITY.key;

pub fn spiderette(suits: SpideretteSuits) -> Arc<GameSpec> {
    let (id, title, run_suits) = match suits {
        SpideretteSuits::One => (
            "spiderette-1suit",
            "Spiderette (one suit)",
            Some(vec![Suit::Spades; 4]),
        ),
        SpideretteSuits::Two => (
            "spiderette-2suit",
            "Spiderette (two suits)",
            Some(vec![Suit::Hearts, Suit::Hearts, Suit::Spades, Suit::Spades]),
        ),
        SpideretteSuits::Four => (IDENTITY.key, IDENTITY.title, None),
    };
    build(
        id,
        title,
        run_suits,
        true,
        SPIDERETTE_SHUFFLE_REVISION,
        suits == SpideretteSuits::Four,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || spider_with_profile(SpiderProfile::Spiderette), CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CountedRuns(7)),
        focus: FocusPolicy::ColumnsAndStock,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Clear four suited runs on a seven-column, one-deck board.",
        layout: "One deck forms seven columns of one through seven cards. Each column shows only its top card, leaving 24 cards in the stock.",
        tip: "Build suited groups and uncover the bottom of the longer columns before the last short row.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["runs", "same suit", "stock rows", "one deck"],
    navigation: Navigation::Piles,
});
