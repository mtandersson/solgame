use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("snow-bridge", "Snow Bridge", None);
pub const SNOW_BRIDGE: &str = IDENTITY.key;

pub fn snow_bridge() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::None,
            heights: [6, 5, 4, 3, 2, 1, 2, 3, 4, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, snow_bridge, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down by alternating colour. Move ordered runs.",
        layout: "Deal across ten columns (6, 5, 4, 3, 2, 1, 2, 3, 4, 5 cards). Expose up to 1 per column.",
        stock: "Draw 1 at a time from 69 cards. Two redeals.",
        tip: "Avoid closing short columns until their last card can reach a foundation.",
        objective: "Build eight suited foundations from Ace up to King.",
        moves: &[
            "Build down by alternating colour.",
            "Move ordered runs. Empty columns stay closed.",
            "Draw 1 at a time from 69 cards. Two redeals.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "by alternating colour", "runs", "draw 1"],
    navigation: Navigation::Piles,
});
