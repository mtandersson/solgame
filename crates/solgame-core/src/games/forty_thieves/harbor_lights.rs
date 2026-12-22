use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};

pub const HARBOR_LIGHTS: &str = "harbor-lights";

pub fn harbor_lights() -> Arc<GameSpec> {
    build_table(
        HARBOR_LIGHTS,
        "Harbor Lights",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [3, 5, 3, 5, 3, 5, 3, 5, 3, 5],
            visible: 3,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(HARBOR_LIGHTS, harbor_lights, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Harbor Lights",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build up or down in suit. Move ordered runs.",
        layout: "Deal across ten columns (3, 5, 3, 5, 3, 5, 3, 5, 3, 5 cards). Expose up to 3 per column.",
        stock: "Draw 2 at a time from 64 cards. Two redeals.",
        tip: "Reverse direction within a suited run to free an outer card.",
        objective: "Build eight suited foundations from Ace up to King.",
        moves: &[
            "Build up or down in suit.",
            "Move ordered runs. Any card can lead into a space.",
            "Draw 2 at a time from 64 cards. Two redeals.",
            "Build foundations by suit from Ace up to King.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "in suit", "runs", "draw 2"],
    navigation: Navigation::Piles,
});
