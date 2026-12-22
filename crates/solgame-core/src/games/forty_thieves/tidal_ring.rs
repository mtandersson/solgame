use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

pub const TIDAL_RING: &str = "tidal-ring";

pub fn tidal_ring() -> Arc<GameSpec> {
    build_table(
        TIDAL_RING,
        "Tidal Ring",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
            visible: 5,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(
    TIDAL_RING,
    tidal_ring,
    Metadata {
        desktop: DesktopProfile::DEFAULT,
        name: "Tidal Ring",
        family: Family::FreeCell,
        rules: RuleText {
            summary: "Build down (King on Ace allowed) regardless of suit. Move ordered runs.",
            layout: "Deal across ten columns (5, 5, 5, 5, 5, 5, 5, 5, 5, 5 cards). All face up.",
            stock: "Draw 1 at a time from 54 cards. No redeals.",
            tip: "Loop a King onto an Ace to clear a longer run before splitting it.",
            objective: "Build eight suited foundations from Ace up to King.",
            moves: &[
                "Build down (King on Ace allowed) regardless of suit.",
                "Move ordered runs. Kings lead into spaces.",
                "Draw 1 at a time from 54 cards. No redeals.",
                "Build foundations by suit from Ace up to King.",
            ],
        },
        difficulty: Difficulty::Hard,
        tags: &["two decks", "regardless of suit", "runs", "draw 1"],
        navigation: Navigation::Piles,
    },
);
