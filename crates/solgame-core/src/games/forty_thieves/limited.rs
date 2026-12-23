use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("limited", "Limited", None);
pub const LIMITED: &str = IDENTITY.key;

pub fn limited() -> Arc<GameSpec> {
    classic_stock_game(
        IDENTITY,
        (12, 3),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    limited,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(12)),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Build down on the tableau in the same suit and build suited foundations.",
            layout: "Twelve columns of three open cards.",
            tip: "Keep spare columns open to break apart short sequences.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "draw one", "foundation building"],
        navigation: Navigation::Piles,
    },
);
