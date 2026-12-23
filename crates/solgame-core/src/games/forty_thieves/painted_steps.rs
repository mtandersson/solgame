use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("painted-steps", "Painted Steps", None);
pub const PAINTED_STEPS: &str = IDENTITY.key;

pub fn painted_steps() -> Arc<GameSpec> {
    build_table(
        IDENTITY.key,
        IDENTITY.title,
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 6, 7, 6, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, painted_steps, CatalogDetails {
    desktop: DesktopProfile::DEFAULT,
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Build down by matching colour. Move ordered runs.",
        layout: "Deal across ten columns (1, 2, 3, 4, 5, 6, 7, 6, 5, 4 cards). Expose up to 2 per column.",
        stock: "Draw 3 at a time from 61 cards. Two redeals.",
        tip: "Uncover the seventh card before spending your last open column.",
        objective: "Build eight suited foundations from Ace up to King.",
        moves: &[
            "Build down by matching colour.",
            "Move ordered runs. Any card can lead into a space.",
            "Draw 3 at a time from 61 cards. Two redeals.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "by matching colour", "runs", "draw 3"],
    navigation: Navigation::Piles,
});
