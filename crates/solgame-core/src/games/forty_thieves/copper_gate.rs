use std::sync::Arc;

use super::builders::{build_table, Supply, TableRules};
use crate::engine::registry::{
    Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
};
use crate::engine::{ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule};
use crate::Rank;

pub const COPPER_GATE: &str = "copper-gate";

pub fn copper_gate() -> Arc<GameSpec> {
    build_table(
        COPPER_GATE,
        "Copper Gate",
        TableRules {
            cells: 0,
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [4; 10],
            visible: 4,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub(crate) const DEFINITION: Definition = Definition::new(COPPER_GATE, copper_gate, Metadata {
    desktop: DesktopProfile::DEFAULT,
    name: "Copper Gate",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Move alternating runs and open gates for Kings.",
        layout: "Deal four face-up cards to each of ten columns and leave the other 64 in the stock.",
        stock: "Turn one card onto the waste at a time; only its top card is playable and there are no redeals.",
        tip: "Clear a column when a King is ready to lead a new run.",
        objective: "Move all 104 cards to the foundations.",
        moves: &[
            "Each column begins with four exposed cards.",
            "Build down by alternating colour. Move matching runs. Only Kings can lead into gaps.",
            "Draw one card to the waste. You cannot recycle the stock.",
            "Start each foundation with an Ace and build upward in that suit.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating", "kings", "one pass"],
    navigation: Navigation::Piles,
});
