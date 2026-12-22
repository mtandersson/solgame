use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

pub const AMBER_LOCK: &str = "amber-lock";

pub fn amber_lock() -> Arc<GameSpec> {
    build_table(
        AMBER_LOCK,
        "Amber Lock",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [4, 1, 4, 1, 4, 1, 4, 1, 4, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(AMBER_LOCK, amber_lock, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Amber Lock",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) by matching colour. Move ordered runs.",
        layout: "1 holding cell. Deal across ten columns (4, 1, 4, 1, 4, 1, 4, 1, 4, 1 cards). Expose up to 1 per column.",
        stock: "Draw 1 at a time from 27 cards. One redeal.",
        tip: "Keep the single cell open until a King is ready to unlock a column.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) by matching colour.",
            "Move ordered runs. Kings lead into spaces.",
            "Park a column or waste card in a free cell. Draw 1 at a time from 27 cards. One redeal.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "by matching colour", "runs", "draw 1"],
    navigation: Navigation::Piles,
});
