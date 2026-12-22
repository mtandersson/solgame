use std::sync::Arc;

use super::builders::{refill_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

pub const TURNING_MILL: &str = "turning-mill";

pub fn turning_mill() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        TURNING_MILL,
        "Turning Mill",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [3, 2, 1, 2, 3, 4, 5, 4, 3, 2],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(TURNING_MILL, turning_mill, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Turning Mill",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down (King on Ace allowed) regardless of suit. Move single cards.",
        layout: "4 holding cells. Deal across ten columns (3, 2, 1, 2, 3, 4, 5, 4, 3, 2 cards). Expose up to 1 per column.",
        stock: "Stock fills gaps automatically. Draw 1 at a time from 23 cards. Two redeals.",
        tip: "Keep cells empty near the end. Columns close once the stock runs dry.",
        objective: "Build four suited foundations from Ace up to King.",
        moves: &[
            "Build down (King on Ace allowed) regardless of suit.",
            "Move single cards. Empty columns stay closed.",
            "Stock fills gaps first. Park a column or waste card in a cell.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["holding cells", "regardless of suit", "single card", "draw 1"],
    navigation: Navigation::Piles,
});
