use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("maria", "Maria", None);
pub const MARIA: &str = IDENTITY.key;

pub fn maria() -> Arc<GameSpec> {
    classic_stock_game(
        IDENTITY,
        (9, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Alternating,
            suit: SuitRule::Any,
        },
        MaxRun::OneWithEmptyBuffers,
        false,
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, maria, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down on the tableau of the opposite colour and build suited foundations.",
        layout: "Nine columns of four open cards.",
        tip: "Spare columns let you move a linked stack when every card could make the trip separately.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "foundation building"],
    navigation: Navigation::Piles,
});
