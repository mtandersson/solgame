use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
    Strip,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole,
};

pub const NAPOLEONS_SHOULDER: &str = "napoleons-shoulder";

pub fn napoleons_shoulder() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        NAPOLEONS_SHOULDER,
        "Napoleon's Shoulder",
        (12, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        MaxRun::One,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.empty = EmptyAccepts::None;
        }
    }
    spec.validate().expect("valid Napoleon's Shoulder rules");
    game
}

pub(crate) const DEFINITION: Definition = Definition::new(
    NAPOLEONS_SHOULDER,
    napoleons_shoulder,
    Metadata {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::WideStock(12)),
            ..DesktopProfile::DEFAULT
        },
        name: "Napoleon's Shoulder",
        family: Family::FreeCell,
        rules: RuleText {
            summary: "Build down by rank and reserve empty columns for cards from the waste.",
            layout: "Twelve columns start with four open cards each.",
            stock: "Draw one card at a time; the waste cannot be turned over.",
            tip: "Clearing a column gives the next hard-to-place waste card somewhere to go.",
            objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
            moves: &[
                "Move one exposed card onto a card exactly one rank higher, regardless of suit.",
                "Only the top waste card can fill an empty column.",
                "Play to the foundations in suit; cards at home stay there.",
            ],
        },
        difficulty: Difficulty::Moderate,
        tags: &["two decks", "draw one", "foundation building"],
        navigation: Navigation::Piles,
    },
);
