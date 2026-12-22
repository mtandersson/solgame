use std::sync::Arc;

use super::builders::classic_stock_game;
use crate::engine::registry::{
    BoardProfile, Definition, DesktopProfile, Difficulty, Family, Metadata, Navigation, RuleText,
    Strip,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole};
use crate::Suit;

pub const NAPOLEONS_SQUARE: &str = "napoleons-square";

pub fn napoleons_square() -> Arc<GameSpec> {
    let mut game = classic_stock_game(
        NAPOLEONS_SQUARE,
        "Napoleon's Square",
        (12, 4),
        Link {
            rank: RankStep::Descending,
            colour: ColourRule::Any,
            suit: SuitRule::Same,
        },
        MaxRun::Unlimited,
        false,
    );
    let spec = Arc::make_mut(&mut game);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .enumerate()
    {
        zone.fixed_suit = Some(Suit::ALL[i / 2]);
    }
    spec.validate().expect("valid Napoleon's Square rules");
    game
}

pub(crate) const DEFINITION: Definition = Definition::new(NAPOLEONS_SQUARE, napoleons_square, Metadata {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(12)), ..DesktopProfile::DEFAULT },
    name: "Napoleon's Square",
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Build down with suited runs and build up suited foundations.",
        layout: "Twelve columns of four open cards; 56 cards in the stock.",
        stock: "Draw one card at a time; the waste cannot be turned over.",
        tip: "Keep suited sequences together to move several cards in one turn.",
        objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
        moves: &["Place a single card or descending suited run on the next higher card of that suit, or in an empty column.", "Only the top waste card can be played. Foundation cards stay where they are."],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "draw one", "foundation building"],
    navigation: Navigation::Piles,
});
